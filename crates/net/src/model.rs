//! AnteZero's policy network (`agent/src/antezero_agent/model.py`), its greedy choice only: a
//! pre-norm transformer over the state's tokens, a head that scores each legal op, and two
//! pointers for the cards an op takes and the place a move goes to.

use std::collections::HashMap;

use sim::obs::{self, OpKind};

/// Width of a token.
const D: usize = 256;
const HEADS: usize = 8;
const LAYERS: usize = 6;
const MAX_CARDS: usize = 5;
const MAX_DEST: usize = 32;
const NEG: f32 = -1e9;

/// `rows` x `cols`, by rows.
#[derive(Clone)]
struct Mat {
    rows: usize,
    cols: usize,
    d: Vec<f32>,
}

impl Mat {
    fn zeros(rows: usize, cols: usize) -> Mat {
        Mat { rows, cols, d: vec![0.0; rows * cols] }
    }
    fn row(&self, i: usize) -> &[f32] {
        &self.d[i * self.cols..(i + 1) * self.cols]
    }
    fn row_mut(&mut self, i: usize) -> &mut [f32] {
        &mut self.d[i * self.cols..(i + 1) * self.cols]
    }
}

/// `c = a b`, each matrix given as its first value and its strides (between rows, between
/// columns). The slices are checked to hold every value the strides reach.
#[allow(clippy::too_many_arguments)]
fn gemm(m: usize, k: usize, n: usize, scale: f32, a: &[f32], rsa: usize, csa: usize, b: &[f32], rsb: usize, csb: usize, c: &mut [f32], rsc: usize) {
    if m == 0 || n == 0 || k == 0 {
        return;
    }
    assert!((m - 1) * rsa + (k - 1) * csa < a.len());
    assert!((k - 1) * rsb + (n - 1) * csb < b.len());
    assert!((m - 1) * rsc + (n - 1) < c.len());
    // SAFETY: every index the call reads or writes is within the slices (asserted above)
    unsafe {
        matrixmultiply::sgemm(m, k, n, scale, a.as_ptr(), rsa as isize, csa as isize, b.as_ptr(), rsb as isize, csb as isize, 0.0, c.as_mut_ptr(), rsc as isize, 1);
    }
}

struct Linear {
    /// [out, in]
    w: Mat,
    b: Option<Vec<f32>>,
}

impl Linear {
    fn run(&self, x: &Mat) -> Mat {
        let (out, inp) = (self.w.rows, self.w.cols);
        assert_eq!(x.cols, inp);
        let mut y = Mat::zeros(x.rows, out);
        gemm(x.rows, inp, out, 1.0, &x.d, inp, 1, &self.w.d, 1, inp, &mut y.d, out);
        if let Some(b) = &self.b {
            for row in y.d.chunks_mut(out) {
                add(row, b);
            }
        }
        y
    }
    fn one(&self, x: &[f32]) -> Vec<f32> {
        self.run(&Mat { rows: 1, cols: x.len(), d: x.to_vec() }).d
    }
}

struct Norm {
    w: Vec<f32>,
    b: Vec<f32>,
}

impl Norm {
    fn row(&self, x: &mut [f32]) {
        let n = x.len() as f32;
        let mean = x.iter().sum::<f32>() / n;
        let var = x.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n;
        let k = 1.0 / (var + 1e-5).sqrt();
        for ((v, w), b) in x.iter_mut().zip(&self.w).zip(&self.b) {
            *v = (*v - mean) * k * w + b;
        }
    }
    fn run(&self, x: &Mat) -> Mat {
        let mut y = x.clone();
        for row in y.d.chunks_mut(y.cols) {
            self.row(row);
        }
        y
    }
}

/// Linear, GELU, linear.
struct Mlp(Linear, Linear);

impl Mlp {
    fn run(&self, x: &Mat) -> Mat {
        let mut h = self.0.run(x);
        gelu(&mut h.d);
        self.1.run(&h)
    }
}

fn gelu(x: &mut [f32]) {
    for v in x {
        *v *= 0.5 * (1.0 + libm::erff(*v * std::f32::consts::FRAC_1_SQRT_2));
    }
}

fn add(to: &mut [f32], x: &[f32]) {
    for (a, b) in to.iter_mut().zip(x) {
        *a += b;
    }
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// The first of the largest.
fn argmax(x: &[f32]) -> usize {
    (1..x.len()).fold(0, |best, i| if x[i] > x[best] { i } else { best })
}

struct Layer {
    norm1: Norm,
    norm2: Norm,
    attn_in: Linear,
    attn_out: Linear,
    ff1: Linear,
    ff2: Linear,
}

impl Layer {
    fn run(&self, x: &mut Mat) {
        let n = x.rows;
        let qkv = self.attn_in.run(&self.norm1.run(x));
        let d = D / HEADS;
        let mut out = Mat::zeros(n, D);
        let mut scores = vec![0.0f32; n * n];
        let scale = 1.0 / (d as f32).sqrt();
        for h in 0..HEADS {
            let (q, k, v) = (h * d, D + h * d, 2 * D + h * d);
            // q kᵀ: the keys are read column by column
            gemm(n, d, n, scale, &qkv.d[q..], 3 * D, 1, &qkv.d[k..], 1, 3 * D, &mut scores, n);
            for row in scores.chunks_mut(n) {
                let top = row.iter().copied().fold(f32::MIN, f32::max);
                let mut sum = 0.0;
                for v in row.iter_mut() {
                    *v = (*v - top).exp();
                    sum += *v;
                }
                for v in row.iter_mut() {
                    *v /= sum;
                }
            }
            gemm(n, n, d, 1.0, &scores, n, 1, &qkv.d[v..], 3 * D, 1, &mut out.d[h * d..], D);
        }
        add(&mut x.d, &self.attn_out.run(&out).d);
        let mut ff = self.ff1.run(&self.norm2.run(x));
        gelu(&mut ff.d);
        add(&mut x.d, &self.ff2.run(&ff).d);
    }
}

pub struct Net {
    tok_emb: Vec<Mat>,
    tok_lin: Linear,
    glob_emb: Vec<Mat>,
    glob_lin: Linear,
    /// What each card does, one row a center.
    fx: Mat,
    fx_lin: Linear,
    in_norm: Norm,
    layers: Vec<Layer>,
    out_norm: Norm,
    op_kind: Mat,
    op_tgt: Linear,
    op_feat: Linear,
    op_cards: Linear,
    op_score: Mlp,
    ptr_q0: Mlp,
    ptr_k: Linear,
    ptr_upd: Linear,
    ptr_norm: Norm,
    ptr_stop: Linear,
    dst_q: Mlp,
    dst_k: Linear,
    dst_pos: Mat,
}

/// The network's input for one state, as `sim::obs` writes it.
pub struct Input<'a> {
    pub tok_i: &'a [i32],
    pub tok_f: &'a [f32],
    pub glob_i: &'a [i32],
    pub glob_f: &'a [f32],
    /// [n_ops, OP_INT]
    pub ops: &'a [i32],
    /// [n_ops, OP_FLOAT]
    pub ops_f: &'a [f32],
    pub n_tokens: usize,
    pub n_hand: usize,
}

/// The network's choice: the op, the hand cards it takes (a bit each) and the place it moves to.
pub struct Choice {
    pub op: usize,
    pub cards: u32,
    pub dest: u32,
}

/// The weights file (`tools/export_weights.py`): names and matrices.
struct Weights<'a>(HashMap<String, (Vec<usize>, &'a [u8])>);

impl<'a> Weights<'a> {
    fn read(bytes: &'a [u8]) -> Option<Weights<'a>> {
        let mut at = 0usize;
        let mut take = |n: usize| {
            let part = bytes.get(at..at.checked_add(n)?)?;
            at += n;
            Some(part)
        };
        if take(4)? != b"AZW1" {
            return None;
        }
        let count = u32::from_le_bytes(take(4)?.try_into().ok()?);
        let mut all = HashMap::new();
        for _ in 0..count {
            let len = u16::from_le_bytes(take(2)?.try_into().ok()?) as usize;
            let name = String::from_utf8(take(len)?.to_vec()).ok()?;
            let dims: Vec<usize> = (0..take(1)?[0]).map(|_| Some(u32::from_le_bytes(take(4)?.try_into().ok()?) as usize)).collect::<Option<_>>()?;
            let size = dims.iter().try_fold(4usize, |a, &b| a.checked_mul(b))?;
            all.insert(name, (dims, take(size)?));
        }
        Some(Weights(all))
    }

    fn values(&self, name: &str, dims: &[usize]) -> Result<Vec<f32>, String> {
        let (have, data) = self.0.get(name).ok_or_else(|| format!("no weight {name}"))?;
        if have != dims {
            return Err(format!("{name} is {have:?}, not {dims:?}: another simulator's network"));
        }
        Ok(data.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
    }

    fn mat(&self, name: &str, rows: usize, cols: usize) -> Result<Mat, String> {
        Ok(Mat { rows, cols, d: self.values(name, &[rows, cols])? })
    }

    fn linear(&self, name: &str, out: usize, inp: usize) -> Result<Linear, String> {
        let bias = format!("{name}.bias");
        let b = if self.0.contains_key(&bias) { Some(self.values(&bias, &[out])?) } else { None };
        Ok(Linear { w: self.mat(&format!("{name}.weight"), out, inp)?, b })
    }

    fn norm(&self, name: &str) -> Result<Norm, String> {
        Ok(Norm { w: self.values(&format!("{name}.weight"), &[D])?, b: self.values(&format!("{name}.bias"), &[D])? })
    }

    fn mlp(&self, name: &str, inp: usize, out: usize) -> Result<Mlp, String> {
        Ok(Mlp(self.linear(&format!("{name}.0"), D, inp)?, self.linear(&format!("{name}.2"), out, D)?))
    }
}

/// The column of an op's features that is a joker move's order gain.
const GAIN: usize = 5 + obs::OP_ORDER_GAIN;

fn bits(x: i32) -> u32 {
    x as u32
}

impl Net {
    pub fn read(bytes: &[u8]) -> Result<Net, String> {
        let w = Weights::read(bytes).ok_or("not a weights file")?;
        let centers = obs::TOK_VOCAB[1] as usize;
        let fx_width = w.0.get("fx").and_then(|(d, _)| d.get(1).copied()).ok_or("no weight fx")?;
        let emb = |name: &str, vocab: &[i32]| -> Result<Vec<Mat>, String> {
            vocab.iter().enumerate().map(|(k, &v)| w.mat(&format!("{name}.{k}.weight"), v as usize, D)).collect()
        };
        let layer = |i: usize| -> Result<Layer, String> {
            let p = format!("encoder.layers.{i}");
            let attn_in = Linear {
                w: w.mat(&format!("{p}.self_attn.in_proj_weight"), 3 * D, D)?,
                b: Some(w.values(&format!("{p}.self_attn.in_proj_bias"), &[3 * D])?),
            };
            Ok(Layer {
                norm1: w.norm(&format!("{p}.norm1"))?,
                norm2: w.norm(&format!("{p}.norm2"))?,
                attn_in,
                attn_out: w.linear(&format!("{p}.self_attn.out_proj"), D, D)?,
                ff1: w.linear(&format!("{p}.linear1"), 4 * D, D)?,
                ff2: w.linear(&format!("{p}.linear2"), D, 4 * D)?,
            })
        };
        Ok(Net {
            tok_emb: emb("tok_emb", &obs::TOK_VOCAB)?,
            tok_lin: w.linear("tok_lin", D, obs::TOK_FLOAT)?,
            glob_emb: emb("glob_emb", &obs::GLOB_VOCAB)?,
            glob_lin: w.linear("glob_lin", D, obs::GLOB_FLOAT)?,
            fx: w.mat("fx", centers, fx_width)?,
            fx_lin: w.linear("fx_lin", D, fx_width)?,
            in_norm: w.norm("in_norm")?,
            layers: (0..LAYERS).map(layer).collect::<Result<_, _>>()?,
            out_norm: w.norm("out_norm")?,
            op_kind: w.mat("op_kind.weight", OpKind::COUNT as usize, D)?,
            op_tgt: w.linear("op_tgt", D, D)?,
            op_feat: w.linear("op_feat", D, 5 + obs::OP_FLOAT)?,
            op_cards: w.linear("op_cards", D, D)?,
            op_score: w.mlp("op_score", 2 * D, 1)?,
            ptr_q0: w.mlp("ptr_q0", 3 * D, D)?,
            ptr_k: w.linear("ptr_k", D, D)?,
            ptr_upd: w.linear("ptr_upd", D, D)?,
            ptr_norm: w.norm("ptr_norm")?,
            ptr_stop: w.linear("ptr_stop", 1, D)?,
            dst_q: w.mlp("dst_q", 3 * D, D)?,
            dst_k: w.linear("dst_k", D, D)?,
            dst_pos: w.mat("dst_pos.weight", MAX_DEST, D)?,
        })
    }

    /// The likeliest op and, for it, the likeliest cards and place (`Net.act`, deterministic).
    /// `None` without an op to choose.
    pub fn choose(&self, o: &Input<'_>) -> Option<Choice> {
        let n_ops = o.ops.len() / obs::OP_INT;
        if n_ops == 0 {
            return None;
        }
        let (cls, tok) = self.encode(o);

        // the ops' embeddings and scores
        let mut targets = Mat::zeros(n_ops, D);
        let mut feats = Mat::zeros(n_ops, 5 + obs::OP_FLOAT);
        let mut cards = Mat::zeros(n_ops, D);
        for j in 0..n_ops {
            let op = &o.ops[j * obs::OP_INT..(j + 1) * obs::OP_INT];
            if op[1] >= 0 {
                targets.row_mut(j).copy_from_slice(tok.row((op[1] as usize).min(tok.rows - 1)));
            }
            let f = feats.row_mut(j);
            f[0] = op[2] as f32 / 5.0;
            f[1] = op[3] as f32 / 5.0;
            f[2] = op[6] as f32 / 10.0;
            f[3] = bits(op[4]).count_ones() as f32 / 10.0;
            f[4] = bits(op[5]).count_ones() as f32;
            f[5..].copy_from_slice(&o.ops_f[j * obs::OP_FLOAT..(j + 1) * obs::OP_FLOAT]);
            // the mean of the cards the op is fixed to
            let fixed = bits(op[5]);
            for i in (0..obs::MAX_HAND).filter(|i| fixed >> i & 1 == 1) {
                add(cards.row_mut(j), tok.row(i));
            }
            let count = fixed.count_ones().max(1) as f32;
            cards.row_mut(j).iter_mut().for_each(|v| *v /= count);
        }
        let mut op_e = self.op_tgt.run(&targets);
        add(&mut op_e.d, &self.op_feat.run(&feats).d);
        add(&mut op_e.d, &self.op_cards.run(&cards).d);
        for j in 0..n_ops {
            let kind = (o.ops[j * obs::OP_INT].max(0) as usize).min(self.op_kind.rows - 1);
            add(op_e.row_mut(j), self.op_kind.row(kind));
        }
        let mut both = Mat::zeros(n_ops, 2 * D);
        for j in 0..n_ops {
            both.row_mut(j)[..D].copy_from_slice(op_e.row(j));
            both.row_mut(j)[D..].copy_from_slice(&cls);
        }
        let op = argmax(&self.op_score.run(&both).d);

        let row = &o.ops[op * obs::OP_INT..(op + 1) * obs::OP_INT];
        let chosen = op_e.row(op);
        let (mask, first) = self.cards(&cls, &tok, chosen, row, o.n_hand);
        let gain = o.ops_f[op * obs::OP_FLOAT + obs::OP_ORDER_GAIN];
        let dest = self.dest(&cls, &tok, chosen, gain, row, first);
        Some(Choice { op, cards: mask, dest })
    }

    /// -> (the CLS token, the tokens: at least `MAX_HAND` rows).
    fn encode(&self, o: &Input<'_>) -> (Vec<f32>, Mat) {
        let n = o.n_tokens;
        let mut x = self.tok_lin.run(&Mat { rows: n, cols: obs::TOK_FLOAT, d: o.tok_f[..n * obs::TOK_FLOAT].to_vec() });
        let mut fx = Mat::zeros(n, self.fx.cols);
        for t in 0..n {
            let center = (o.tok_i[t * obs::TOK_INT + 1].max(0) as usize).min(self.fx.rows - 1);
            fx.row_mut(t).copy_from_slice(self.fx.row(center));
        }
        add(&mut x.d, &self.fx_lin.run(&fx).d);
        for t in 0..n {
            for (k, emb) in self.tok_emb.iter().enumerate() {
                let id = (o.tok_i[t * obs::TOK_INT + k].max(0) as usize).min(emb.rows - 1);
                add(x.row_mut(t), emb.row(id));
            }
        }
        let mut g = self.glob_lin.one(&o.glob_f[..obs::GLOB_FLOAT]);
        for (k, emb) in self.glob_emb.iter().enumerate() {
            let id = (o.glob_i[k].max(0) as usize).min(emb.rows - 1);
            add(&mut g, emb.row(id));
        }
        g.extend_from_slice(&x.d);
        let mut h = self.in_norm.run(&Mat { rows: n + 1, cols: D, d: g });
        for layer in &self.layers {
            layer.run(&mut h);
        }
        let h = self.out_norm.run(&h);
        let mut tok = Mat::zeros(n.max(obs::MAX_HAND), D);
        tok.d[..n * D].copy_from_slice(&h.d[D..]);
        (h.row(0).to_vec(), tok)
    }

    /// The card pointer: hand cards in increasing order, or stop. -> (their mask, the first).
    fn cards(&self, cls: &[f32], tok: &Mat, op_e: &[f32], op: &[i32], n_hand: usize) -> (u32, usize) {
        let (cmin, cmax) = (op[2].max(0) as usize, op[3].max(0) as usize);
        let (allowed, required) = (bits(op[4]), bits(op[5]));
        let hand = |i: usize| i < n_hand;
        let cand: Vec<bool> = (0..obs::MAX_HAND).map(|i| allowed >> i & 1 == 1 && required >> i & 1 == 0 && hand(i)).collect();
        let hand_tok = Mat { rows: obs::MAX_HAND, cols: D, d: tok.d[..obs::MAX_HAND * D].to_vec() };
        let keys = self.ptr_k.run(&hand_tok);
        let mut input = cls.to_vec();
        input.extend_from_slice(op_e);
        let mut sum = vec![0.0; D];
        for i in (0..obs::MAX_HAND).filter(|i| required >> i & 1 == 1) {
            add(&mut sum, tok.row(i));
        }
        input.extend_from_slice(&sum);
        let mut q = self.ptr_q0.run(&Mat { rows: 1, cols: 3 * D, d: input }).d;
        let mut count = required.count_ones() as usize;
        let (mut mask, mut first, mut next) = (0u32, 0, 0);
        let scale = 1.0 / (D as f32).sqrt();
        for step in 0..MAX_CARDS {
            if cmax == 0 {
                break;
            }
            let can_card = count < cmax;
            let mut normed = q.clone();
            self.ptr_norm.row(&mut normed);
            // 0..32: a card; 32: stop
            let mut logits = [NEG; obs::MAX_HAND + 1];
            for i in next..obs::MAX_HAND {
                // (enough cards left after this one to reach the least the op takes)
                let after = cand[i + 1..].iter().filter(|&&c| c).count();
                if can_card && cand[i] && count + 1 + after >= cmin {
                    logits[i] = dot(&normed, keys.row(i)) * scale;
                }
            }
            if count >= cmin {
                logits[obs::MAX_HAND] = self.ptr_stop.one(&normed)[0];
            }
            let i = argmax(&logits);
            if i >= obs::MAX_HAND || logits[i] <= NEG {
                break;
            }
            mask |= 1 << i;
            if step == 0 {
                first = i;
            }
            add(&mut q, &self.ptr_upd.one(tok.row(i)));
            count += 1;
            next = i + 1;
        }
        (mask, first)
    }

    /// The destination pointer of a move; 0 for any other op.
    fn dest(&self, cls: &[f32], tok: &Mat, op_e: &[f32], gain: f32, op: &[i32], first_card: usize) -> u32 {
        let (kind, places, index) = (op[0], op[6].max(0) as usize, op[7].max(0) as usize);
        if places == 0 {
            return 0;
        }
        let is_hand = kind == OpKind::MoveHand.id();
        let start = if is_hand { 0 } else { (op[1] as i64 - index as i64).max(0) as usize };
        let from = if is_hand { first_card } else { index };
        let last = tok.rows - 1;
        let mut input = cls.to_vec();
        input.extend((0..D).map(|i| op_e[i] - gain * self.op_feat.w.d[i * self.op_feat.w.cols + GAIN]));
        input.extend_from_slice(tok.row((start + from).min(last)));
        let q = self.dst_q.run(&Mat { rows: 1, cols: 3 * D, d: input }).d;
        let mut seen = Mat::zeros(MAX_DEST, D);
        for p in 0..MAX_DEST {
            seen.row_mut(p).copy_from_slice(tok.row((start + p).min(last)));
        }
        let mut keys = self.dst_k.run(&seen);
        add(&mut keys.d, &self.dst_pos.d);
        let logits: Vec<f32> = (0..MAX_DEST).map(|p| if p < places && p != from { dot(&q, keys.row(p)) } else { NEG }).collect();
        argmax(&logits) as u32
    }
}
