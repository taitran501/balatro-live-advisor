"""Prepares or averages AnteZero checkpoints for free-GPU fine-tuning (Kaggle/Colab).

Subcommands:
    init     Convert a released checkpoint (e.g. antezero-v0.2.0.pt, which has no
             optimizer state) into a resumable start.pt configured for Kaggle/Colab
             free GPUs (T4/P100) across all 15 decks and Stakes 1-8.
    average  Average model weights from multiple u*.pt checkpoints into one .pt file
             ready for tools/export_weights.py.

Usage:
    python tools/finetune/prepare_start.py init --in antezero-v0.2.0.pt --out start.pt
    python tools/finetune/prepare_start.py average --out avg.pt u20.pt u40.pt u60.pt

The model and simulator are namecallfilter/antezero (MIT), pinned to commit
c6f68bf3b03fcf972fc743361aeb56b7f9a90a18.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import torch
from antezero_agent.config import Config
from antezero_agent.model import Net
from antezero_agent.runtime import read_checkpoint

ALL_DECKS = [
    "b_red",
    "b_blue",
    "b_yellow",
    "b_green",
    "b_black",
    "b_magic",
    "b_nebula",
    "b_ghost",
    "b_abandoned",
    "b_checkered",
    "b_zodiac",
    "b_painted",
    "b_anaglyph",
    "b_plasma",
    "b_erratic",
]


def _parse_decks(raw: str) -> list[str]:
    if raw.strip().lower() == "all":
        return list(ALL_DECKS)
    decks = [d.strip() for d in raw.split(",") if d.strip()]
    return [d if d.startswith("b_") else f"b_{d}" for d in decks]


def _parse_stakes(raw: str) -> list[int]:
    stakes = [int(x.strip()) for x in raw.split(",") if x.strip()]
    for s in stakes:
        if not 1 <= s <= 8:
            raise ValueError(f"stake must be in 1..=8, got {s}")
    return stakes


def cmd_init(args: argparse.Namespace) -> None:
    src = Path(args.src)
    out = Path(args.out)
    ck = read_checkpoint(src)
    cfg = Config.from_dict(ck["config"])

    cfg.name = args.name
    cfg.run_dir = args.run_dir

    # Architecture must stay compatible with crates/net (d=256, L=6, H=8).
    # T4 (sm_75) and P100 (sm_60) lack hardware bf16, so disable bf16_encoder by default.
    cfg.model.bf16_encoder = bool(args.bf16)

    # Environment: all 15 decks and requested stakes, keeping allow_skip=False to match crates/net.
    cfg.env.backs = _parse_decks(args.decks)
    cfg.env.stakes = _parse_stakes(args.stakes)
    cfg.env.num_envs = args.num_envs
    cfg.env.threads = 0  # auto-detect vCPU count (v0.2.0 hardcoded 20)
    cfg.env.allow_skip = bool(args.allow_skip)
    cfg.env.endless = False
    cfg.env.play_candidates = 8
    cfg.env.build_previews = True
    cfg.env.order_gain = True
    cfg.env.snapshot_prob = args.snapshot_prob
    cfg.env.snapshot_min_ante = args.snapshot_min_ante
    cfg.env.curriculum = bool(args.curriculum)
    cfg.env.curriculum_target = args.curriculum_target
    cfg.env.curriculum_min_episodes = args.curriculum_min_episodes
    cfg.env.seed = args.seed

    # PPO settings tuned for free-GPU RAM/VRAM budgets.
    cfg.ppo.rollout_len = args.rollout_len
    cfg.ppo.minibatches = args.minibatches
    cfg.ppo.grad_accum = args.grad_accum
    cfg.ppo.epochs = args.epochs
    cfg.ppo.learn_frac = args.learn_frac
    cfg.ppo.rollout_obs_on_cpu = True
    cfg.ppo.recompute_logp = False
    cfg.ppo.fast_rollout = 0
    cfg.ppo.act_chunks = 1
    cfg.ppo.amp = False
    cfg.ppo.amp_cpu = False
    cfg.ppo.compile = bool(args.compile)  # v0.2.0 hardcoded True (crashes/stalls on T4/P100/Windows)
    cfg.ppo.lr = args.lr
    cfg.ppo.lr_final = args.lr_final
    cfg.ppo.warmup_updates = args.warmup_updates
    cfg.ppo.ent_coef = args.ent_coef
    cfg.ppo.ent_coef_final = args.ent_coef_final
    cfg.ppo.shop_ent_mult = args.shop_ent_mult
    cfg.ppo.total_steps = args.total_steps

    # Keep checkpoint's frozen decoupled critic if present and requested.
    use_critic = bool(args.use_critic and "critic" in ck)
    cfg.ppo.critic = "embedded" if use_critic else ""
    cfg.ppo.critic_learn = 0

    # Checkpointing and in-run eval cadence.
    cfg.save_every = args.save_every
    cfg.eval_every = args.eval_every
    cfg.eval_episodes = args.eval_episodes
    cfg.log_every = 1

    cfg.validate()

    # Instantiate model and fresh AdamW optimizer matching train.py exactly.
    model = Net(cfg.model, ck["model"].get("fx"))
    model.load_state_dict(ck["model"])
    opt = torch.optim.AdamW(model.parameters(), lr=cfg.ppo.lr, weight_decay=cfg.ppo.weight_decay, eps=1e-5)

    out_ck = {
        "model": model.state_dict(),
        "opt": opt.state_dict(),
        "config": json.loads(cfg.to_json()),
        "update": 0,
        "steps": 0,
        "obs_schema": ck["obs_schema"],
        "curriculum": [],
    }
    if use_critic:
        out_ck["critic"] = ck["critic"]

    out.parent.mkdir(parents=True, exist_ok=True)
    tmp = out.with_suffix(".tmp")
    torch.save(out_ck, tmp)
    tmp.replace(out)

    batch = cfg.env.num_envs * cfg.ppo.rollout_len
    est_ram_gb = batch * 34_000 / (1024**3)
    print(f"Wrote {out} ({out.stat().st_size / (1024**2):.1f} MB)")
    print(f"  model: d={cfg.model.d_model} L={cfg.model.n_layers} H={cfg.model.n_heads} bf16_encoder={cfg.model.bf16_encoder}")
    print(f"  critic: {'embedded (frozen from source)' if use_critic else 'off'}")
    print(f"  env: {len(cfg.env.backs)} decks, stakes={cfg.env.stakes}, curriculum={cfg.env.curriculum}, allow_skip={cfg.env.allow_skip}")
    print(f"  rollout: num_envs={cfg.env.num_envs} x len={cfg.ppo.rollout_len} = {batch:,} steps/update (~{est_ram_gb:.2f} GB RAM)")
    print(f"  ppo: mb={cfg.ppo.minibatches} grad_accum={cfg.ppo.grad_accum} epochs={cfg.ppo.epochs} learn_frac={cfg.ppo.learn_frac} lr={cfg.ppo.lr}->{cfg.ppo.lr_final}")
    print(f"  source was: update={ck.get('update')} steps={ck.get('steps', 0):,}")


def cmd_average(args: argparse.Namespace) -> None:
    paths = [Path(p) for p in args.checkpoints]
    if not paths:
        raise ValueError("pass at least one checkpoint to average")
    cks = [read_checkpoint(p) for p in paths]
    ref_schema = cks[0]["obs_schema"]
    for p, ck in zip(paths[1:], cks[1:]):
        if ck["obs_schema"] != ref_schema:
            raise ValueError(f"{p} has a different obs_schema than {paths[0]}")

    keys = list(cks[0]["model"].keys())
    avg_model: dict[str, torch.Tensor] = {}
    for k in keys:
        t0 = cks[0]["model"][k]
        if t0.is_floating_point():
            acc = sum(ck["model"][k].float() for ck in cks) / len(cks)
            avg_model[k] = acc.to(t0.dtype)
        else:
            avg_model[k] = t0.clone()

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out_ck = {
        "model": avg_model,
        "config": cks[-1]["config"],
        "update": cks[-1].get("update", 0),
        "steps": cks[-1].get("steps", 0),
        "obs_schema": ref_schema,
    }
    if "critic" in cks[-1]:
        out_ck["critic"] = cks[-1]["critic"]
    tmp = out.with_suffix(".tmp")
    torch.save(out_ck, tmp)
    tmp.replace(out)
    print(f"Averaged {len(paths)} checkpoints -> {out} ({out.stat().st_size / (1024**2):.1f} MB)")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)

    p_init = sub.add_parser("init", help="Convert a released checkpoint into a resumable start.pt")
    p_init.add_argument("--in", dest="src", required=True, help="Source checkpoint (e.g. antezero-v0.2.0.pt)")
    p_init.add_argument("--out", required=True, help="Output resumable checkpoint (e.g. start.pt)")
    p_init.add_argument("--name", default="ft_all_decks")
    p_init.add_argument("--run-dir", default="runs")
    p_init.add_argument("--num-envs", type=int, default=256)
    p_init.add_argument("--rollout-len", type=int, default=128)
    p_init.add_argument("--minibatches", type=int, default=16)
    p_init.add_argument("--grad-accum", type=int, default=2)
    p_init.add_argument("--epochs", type=int, default=1)
    p_init.add_argument("--learn-frac", type=float, default=0.5)
    p_init.add_argument("--lr", type=float, default=2e-5)
    p_init.add_argument("--lr-final", type=float, default=1e-5)
    p_init.add_argument("--warmup-updates", type=int, default=10)
    p_init.add_argument("--ent-coef", type=float, default=0.002)
    p_init.add_argument("--ent-coef-final", type=float, default=0.0007)
    p_init.add_argument("--shop-ent-mult", type=float, default=2.5)
    p_init.add_argument("--total-steps", type=int, default=200_000_000)
    p_init.add_argument("--decks", default="all", help="'all' or comma-separated deck names")
    p_init.add_argument("--stakes", default="1,2,3,4,5,6,7,8", help="Comma-separated stakes 1..8")
    p_init.add_argument("--curriculum", action="store_true", help="Enable stake curriculum (start with e.g. --stakes 1)")
    p_init.add_argument("--curriculum-target", type=float, default=0.75)
    p_init.add_argument("--curriculum-min-episodes", type=int, default=1000)
    p_init.add_argument("--allow-skip", action="store_true", help="Offer skipping blinds during training (crates/net sets False)")
    p_init.add_argument("--snapshot-prob", type=float, default=0.20)
    p_init.add_argument("--snapshot-min-ante", type=int, default=4)
    p_init.add_argument("--save-every", type=int, default=20)
    p_init.add_argument("--eval-every", type=int, default=50)
    p_init.add_argument("--eval-episodes", type=int, default=128)
    p_init.add_argument("--seed", type=int, default=42)
    p_init.add_argument("--bf16", action="store_true", help="Keep model.bf16_encoder=True (Ampere+ GPUs only; off for T4/P100)")
    p_init.add_argument("--compile", action="store_true", help="Enable torch.compile on the encoder (off by default for T4/P100/Windows stability)")
    p_init.add_argument("--no-critic", dest="use_critic", action="store_false", help="Drop frozen decoupled critic from checkpoint")
    p_init.set_defaults(use_critic=True, func=cmd_init)

    p_avg = sub.add_parser("average", help="Average model weights across u*.pt checkpoints")
    p_avg.add_argument("--out", required=True)
    p_avg.add_argument("checkpoints", nargs="+")
    p_avg.set_defaults(func=cmd_average)

    args = ap.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
