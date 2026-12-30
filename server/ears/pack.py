#!/usr/bin/env python3
"""Packs `ears.bin`, what the server listens with, out of Whisper tiny.en as sherpa-onnx has exported it.

    pip install onnx numpy regex wordfreq
    python pack.py FOLDER_WITH_THE_EXPORT ears.bin

The export is sherpa-onnx-whisper-tiny.en.tar.bz2 among the releases of https://github.com/k2-fsa/sherpa-onnx (tag
asr-models). The weights become whole numbers of 8 bits with a scale for each row, and only those pieces of words are kept
that are likely to be said in the game: six thousand common words, and every name in its tables. New names need no new
file, for whatever there is no piece for is spelt, but they are recognised better with one.
"""
import base64, glob, os, re, struct, sys
import numpy as np, onnx, regex, wordfreq
from onnx import numpy_helper

EXPORT, OUT = sys.argv[1], sys.argv[2]
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..')
END, START, BEFORE, PLAIN = 50256, 50257, 50360, 50362
LAYERS = range(4)

# ---------- the weights, by name where they have one and in order where they do not ----------
def load(f):
    l = [(t.name, numpy_helper.to_array(t)) for t in onnx.load(os.path.join(EXPORT, f)).graph.initializer]
    l = [(n, a) for n, a in l if a.size > 300]
    return {n: a for n, a in l if not n.startswith('onnx::')}, [a for n, a in l if n.startswith('onnx::')]
W, enc = load('tiny.en-encoder.onnx')
named, dec = load('tiny.en-decoder.onnx')
W.update(named)
W['c1'], W['c2'] = (enc[0], enc[1]), (enc[2], enc[3])
enc = enc[4:]
def take(l, *names):
    """q, v and out have something that is added and k has not. What is added comes first."""
    for n in names:
        W[n] = (l.pop(0), None) if n.endswith('.k') else (lambda add, w: (w, add))(l.pop(0), l.pop(0))
for i in LAYERS:
    take(enc, f'e{i}.q', f'e{i}.k', f'e{i}.v', f'e{i}.o', f'e{i}.a', f'e{i}.b')
for i in LAYERS:
    take(dec, f'd{i}.q', f'd{i}.k', f'd{i}.v', f'd{i}.o', f'x{i}.q', f'x{i}.o', f'd{i}.a', f'd{i}.b')
    take(enc, f'x{i}.k', f'x{i}.v')
assert not enc and not dec

# ---------- the pieces of words ----------
PIECES = [base64.b64decode(l.split()[0]) for l in open(os.path.join(EXPORT, 'tiny.en-tokens.txt'))]
RANK = {t: i for i, t in enumerate(PIECES)}
WORDS = regex.compile(r"""'(?:[sdmt]|ll|ve|re)| ?\p{L}+| ?\p{N}+| ?[^\s\p{L}\p{N}]+|\s+(?!\S)|\s+""")
def cut(t):
    out = []
    for w in WORDS.findall(t):
        p = [bytes([c]) for c in w.encode()]
        while len(p) > 1:
            r, i = min((RANK.get(p[i] + p[i + 1], 1 << 30), i) for i in range(len(p) - 1))
            if r == 1 << 30:
                break
            p[i:i + 2] = [p[i] + p[i + 1]]
        out += [RANK[q] for q in p]
    return out
keep = set(range(256))
for w in wordfreq.top_n_list('en', 6000):
    keep.update(cut(' ' + w.lower()) + cut(' ' + w.capitalize()))
for f in glob.glob(ROOT + '/lore/src/*.rs') + [ROOT + '/game/src/play/words.rs']:
    for s in re.findall(r'"([^"\\\n]{3,40})"', open(f).read()):
        for n in re.findall(r"[A-Z][A-Za-z’]+", s):
            keep.update(cut(' ' + n.replace('’', "'")))
for q in ('?', '!', '.', ',', "'s", "'t", "'re", "'m", "'ll", "'ve", "'d", '-', ':', '...', '."', '?"', *(f' {i}' for i in range(101))):
    keep.update(cut(q))
ids = sorted(keep) + [END, START, BEFORE, PLAIN]
print(len(ids), 'pieces of words')

# ---------- and all of it one after another, the way `Ears::read` in server/src/ears.rs takes it ----------
f = open(OUT, 'wb')
f.write(b'EARS1\0\0\0' + struct.pack('<I', len(ids) - 4))
for i in ids[:-4]:
    f.write(bytes([len(PIECES[i])]) + PIECES[i])
def plain(a):
    f.write(np.asarray(a, '<f4').tobytes())
def small(a):
    a = np.asarray(a, np.float32)
    s = np.abs(a).max(1)
    s[s == 0] = 1
    plain(s / 127)
    f.write(np.clip(np.rint(a / (s[:, None] / 127)), -127, 127).astype(np.int8).tobytes())
def step(n):
    small(W[n][0].T)
    if W[n][1] is not None:
        plain(W[n][1])
def even(n):
    plain(W[n + '.weight'])
    plain(W[n + '.bias'])
for c in ('c1', 'c2'):
    small(W[c][0].reshape(384, -1))
    plain(W[c][1])
for i in LAYERS:
    even(f'audioEncoder.blocks.{i}.attn_ln')
    [step(f'e{i}.{k}') for k in 'qkvo']
    even(f'audioEncoder.blocks.{i}.mlp_ln')
    [step(f'e{i}.{k}') for k in 'ab']
even('audioEncoder.ln_post')
small(W['textDecoder.token_embedding.weight'][ids])
small(W['textDecoder.positional_embedding'][:256])
for i in LAYERS:
    even(f'textDecoder.blocks.{i}.attn_ln')
    [step(f'd{i}.{k}') for k in 'qkvo']
    even(f'textDecoder.blocks.{i}.cross_attn_ln')
    [step(f'x{i}.{k}') for k in 'qkvo']
    even(f'textDecoder.blocks.{i}.mlp_ln')
    [step(f'd{i}.{k}') for k in 'ab']
even('textDecoder.ln')
