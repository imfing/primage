---
name: primage
description: "Compress, convert, resize, rotate, and batch-process images using the primage CLI. Use when asked to optimize image file sizes, convert between JPEG, PNG, WebP, AVIF, QOI, or decode JPEG XL/GIF/TIFF/BMP/ICO/TGA/PNM, resize or constrain image dimensions, or inspect image processing timings."
---

# primage

`primage` is a fast native CLI for compressing, converting, and resizing images in parallel across CPU cores.

Check the installed binary's exact flags and version with:

```sh
primage --help
primage --version
```

## Supported formats

- **Input (decode):** JPEG, PNG, WebP, GIF, TIFF, BMP, ICO, TGA, PNM, QOI, JPEG XL (`.jxl`)
- **Output (encode):**
  - `jpeg` (`jpg`) — MozJPEG, progressive, optimized Huffman, 4:2:0 (<90) / 4:4:4 (≥90), default quality `75`
  - `png` — OxiPNG lossless optimization, default `--png-level 2` (`0`..`6`), optional `--png-interlace`
  - `webp` — libwebp lossy (default quality `75`) or `--lossless`
  - `avif` — ravif/rav1e, default quality `50`, default `--avif-speed 6` (`0` slowest/best .. `10` fastest)
  - `qoi` — lossless

All images pass through an 8-bit RGBA pipeline. Alpha is flattened onto white when encoding JPEG.

## Pipeline order

For each input, `primage` executes stages in this order:

1. Decode input and apply EXIF orientation automatically
2. Apply `--rotate <90|180|270>` (clockwise)
3. Apply `--resize <WxH|Wx|xH>` or `--max-size <PX>` (mutually exclusive; SIMD-accelerated with `--resize-filter`, default `lanczos3`)
4. Encode and write output

## Output naming and safety rules

Understand naming before running batch commands so you don't create unexpected files or errors:

- **Default format:** inferred from `-f/--format`, else `-o` file extension (for a single input), else the input extension. Formats that cannot be encoded (e.g. `.jxl`, `.gif`, `.tiff`, `.bmp`) require `-f` or an explicit `-o` with a supported extension.
- **No `-o`:** writes next to each input. If the target name already exists or matches the input (e.g. recompressing `photo.jpg` as JPEG), `primage` appends `1`, `2`, … to the stem (`photo1.jpg`, or `photo.min1.jpg` with `-s .min`).
- **Explicit `-o FILE` (single input):** never renames automatically; errors if the file exists unless `--overwrite` is passed.
- **Explicit `-o DIR` (multiple inputs or existing directory):** creates the directory if needed and writes outputs inside it, numbering batch name collisions automatically.
- **In-place overwrite:** pass `--overwrite` only when the user explicitly wants original files replaced.

## Common workflows

```sh
# Compress a JPEG to a specific output file
primage photo.jpg -q 75 -o photo-compressed.jpg

# Convert PNG or JPEG XL to WebP
primage hero.png -f webp -q 75 -o hero.webp
primage photo.jxl -f jpeg -q 82 -o photo.jpg

# Convert to AVIF (adjust --avif-speed for speed vs size)
primage hero.png -f avif -q 50 --avif-speed 6 -o hero.avif

# Optimize PNG losslessly (higher --png-level = smaller, slower)
primage screenshot.png --png-level 4 -o screenshot-opt.png

# Constrain longest side to 1600px (never upscales)
primage *.jpg --max-size 1600 -q 78 -o optimized/

# Resize to exact width with automatic aspect-preserving height
primage banner.png --resize 1200x -f webp -q 80 -o banner-1200.webp

# Add a suffix instead of specifying -o
primage *.png --png-level 3 -s .min

# Inspect input metadata, applied orientation/transforms, codec settings, and timings
primage photo.jpg -q 75 -o out.jpg -vv
```

## Caveats

- **`--preview`** renders images via the Kitty graphics protocol and requires stdout to be a supported Unix TTY (Ghostty, kitty, WezTerm, Konsole, Rex). Do not use `--preview` in non-interactive shells or pipes.
- **AVIF decoding** is not included: `.avif` files cannot be used as inputs, and `--preview` cannot display encoded AVIF output.
- **Metadata:** EXIF orientation is applied to pixels before encoding, and output files are re-encoded fresh without preserving arbitrary EXIF/XMP metadata.
- **Partial batch failures:** `primage` processes all valid inputs in a batch, reports per-file errors to stderr, and exits non-zero if any file failed.
