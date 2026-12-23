"""Writes an AnteZero checkpoint's weights as the file the app reads (crates/net).

    python -I tools/export_weights.py antezero-v0.2.0.pt ~/.local/share/balatro-advisor/net.bin

The model and the simulator are namecallfilter/antezero (MIT)."""
import struct
import sys

import torch

checkpoint, out = sys.argv[1:]
weights = torch.load(checkpoint, map_location='cpu', weights_only=True)['model']
with open(out, 'wb') as f:
    f.write(b'AZW1' + struct.pack('<I', len(weights)))
    for name, w in weights.items():
        f.write(struct.pack('<H', len(name)) + name.encode())
        f.write(struct.pack(f'<B{w.ndim}I', w.ndim, *w.shape))
        f.write(w.float().contiguous().numpy().astype('<f4').tobytes())
