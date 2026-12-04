# ML-assisted detection - roadmap & vision

Status: **not implemented** (optional, post-classical). This document captures
intent so the classical detector's design stays compatible with a future ML
layer. Nothing here ships yet.

## Why consider ML at all

The classical pipeline (`detect/`) is deliberately strong: shape-agnostic
concentric-component finders, multi-strategy binarization, perspective
recovery, and confidence-driven Reed-Solomon erasures. It already reads styled,
rotated, blurred, noisy and unevenly-lit codes. ML is **not** needed for the
common case and we will not regress to a "throw a net at it" design.

ML earns its place only at the **hard tail** the classical stages cannot reach:

- Severe motion blur / out-of-focus where module edges are gone.
- Very low resolution (a few pixels per module) needing super-resolution.
- Heavy occlusion / glare / crumpled or curved surfaces (non-planar warp).
- Extreme artistic codes where the finder topology itself is broken.
- Cluttered scenes: locating the symbol before any decoding can start.

## Design principles (keep these true regardless of ML)

1. **ML augments, never replaces, the decoder.** The standards-compliant
   `qrco_core::spec` + Reed-Solomon decode core stays the single source of truth. ML
   only produces a cleaner _input_ (a rectified, deblurred module grid or a
   region proposal), which then flows through the existing
   `sample` → `decode_matrix_with_erasures` path.
2. **Confidence in, confidence out.** Phase 2's per-module confidence channel is
   the natural ML hand-off: a model can emit per-module probabilities that map
   directly onto our erasure hints. No new decode path required.
3. **Pure, portable inference.** Any model must run in WASM (browser, the
   editor's live feedback loop) and on the server. That rules out heavyweight
   native-only runtimes; prefer a small fixed-function net exported to a
   portable format.
4. **Deterministic fallback.** ML is always tried _after_ the classical path and
   must be skippable. A failed/absent model never blocks a classical read.

## Candidate stages (in rough priority order)

### 1. Region proposal / symbol localization (highest value)

A tiny detector that outputs a quadrilateral for each QR in a cluttered frame.
Feeds the existing perspective + sampling stages. This is the most reusable and
the least risky (it does not touch decoding).

### 2. Learned binarization / denoise

A small U-Net-style filter mapping grayscale → clean bi-level, replacing/seeding
Otsu/Sauvola for pathological lighting and texture. Output still goes through
the classical finder + sampler.

### 3. Deblur / super-resolution (overlaps the classical Phase 3 deblur item)

Given a located, low-res or blurred module grid, reconstruct sharper module
centers. Could be a non-ML deconvolution first (Wiener/Richardson-Lucy) and only
later a learned prior. Emits per-module confidence for erasure decoding.

### 4. End-to-end module classifier (last resort)

Directly predict the module matrix (+ per-module confidence) from a rectified
crop. Only justified for codes whose finder topology is destroyed, where the
classical locator cannot establish a grid at all.

## Data & evaluation

- **Training/eval data is synthetic-first.** We can render unlimited labeled
  ground truth via `qrco_render` (every module value is known) and apply the
  same realistic degradation pipeline used by the test corpus
  (`tests/photo_corpus.rs`): blur, noise, geometric warp, JPEG artifacts,
  lighting. This avoids hand-labeling and keeps the repo free of large binary
  fixtures (generated, gitignored).
- **Metric:** scannability rate and payload-exact rate across a degradation
  grid, compared head-to-head against the classical pipeline. ML ships only
  where it strictly dominates on the hard tail without regressing the easy case.
- A small real-photo holdout (not committed) would validate the synthetic-to-real
  gap before any production use.

## Integration sketch

```text
frame ─▶ [ML region proposal?] ─▶ classical binarize/finder/locate
      ─▶ [ML denoise/deblur?]  ─▶ sample (+confidence)
                                 ─▶ decode_matrix_with_erasures
                                 ─▶ qrco_core::spec / Reed-Solomon  (unchanged)
```

Every ML box is optional and bypassable. The contract between stages stays the
existing types (`GrayImage`, the located transform, the confidence vector), so
ML can be slotted in incrementally without reworking the decoder.

## Explicit non-goals

- No dependency on a heavy native ML runtime that cannot target WASM.
- No replacement of the Reed-Solomon / spec decode core.
- No committing of large image/model binaries to the repository.
