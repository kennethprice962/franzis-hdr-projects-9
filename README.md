<h1 align="center">Franzis HDR Projects 9 - HDR Photo Editing Suite on Windows 10/11</h1>

<p align="center"><i>Franzis HDR Projects 9 is a Windows application for merging exposure-bracketed photos into high dynamic range images and tone mapping them into natural or dramatic results. It is aimed at landscape and architectural photographers who shoot difficult light and want control over how shadows and highlights land.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ff8c00?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Franzis HDR Projects 9 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://kennethprice962.github.io/franzis-hdr-projects-9/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Franzis HDR Projects 9

Franzis HDR Projects 9 is a high dynamic range photo editor from Franzis, a German software house known for imaging tools aimed at photographers rather than graphic designers. What separates it from general-purpose editors is that HDR is the center of the workflow: bracketed sets are merged, aligned, and tone mapped in one place, with presets and selective brushes built around that pipeline instead of bolted on as a filter.

The program was built for people who come home from a shoot with three, five, or seven frames of the same scene and need them combined without ghosting or halos. On Windows it opens common camera raw and JPEG files, works alongside a catalog or folder-based library, and exports finished images as TIFF, JPEG, or PSD so they can move on to further retouching elsewhere if needed.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel or AMD dual-core, 2 GHz | Quad-core, 3 GHz or faster |
| RAM | 4 GB | 16 GB or more |
| GPU | OpenGL 2.0 capable | Dedicated GPU with 2 GB VRAM |
| Storage | 2 GB free disk space | SSD with 10 GB free for scratch files |
| Source files | JPEG, TIFF, and common raw formats | Raw bracketed sets of 3 to 9 frames |

## What It Does

* Merges exposure-bracketed photo sets into a single high dynamic range image.
* Aligns handheld frames automatically so small shifts between shots do not blur the result.
* Removes ghosting caused by moving subjects such as leaves, water, or pedestrians between exposures.
* Applies tone mapping presets that control contrast, saturation, and highlight recovery in one click.
* Lets you paint corrections onto selected areas with a brush instead of adjusting the whole frame.
* Processes an entire folder of bracketed sets in a batch queue with consistent settings.
* Exports finished images to TIFF, JPEG, or PSD at the resolution and color depth you choose.

## Why It's Useful

A camera sensor cannot capture the full range between a bright sky and a shadowed foreground in one frame, so photographers shoot several exposures and combine them later. Doing that by hand in a general editor means layer masks, blend modes, and a lot of guessing. HDR Projects 9 takes the whole set, lines the frames up, and produces a merged image in a few clicks, which is the difference between finishing a shoot in an evening and leaving it in a folder for a month.

Architectural work runs into the same problem indoors, where windows blow out while room interiors go dark. The alignment and ghost removal matter here because people walking through a lobby or trees moving in the wind will otherwise leave visible artifacts in the merge. Having those handled automatically means fewer reshoots and less time spent cloning out problems afterward.

Batch processing is the quiet reason many people keep it installed. A real estate or landscape photographer may return with dozens of bracketed sets from one day, and running them through a saved preset in a queue turns an all-night manual job into something that finishes while you sleep. The selective brush then handles the handful of images that need individual attention without forcing a full manual retouch on every file.

## Getting Started

1. Run the installer, accept the license terms, and let it place the program in the default folder; launch it from the Start menu when setup finishes.
2. Open the bracketed set with File > Open and select all frames from the shoot at once, or drag the folder onto the main window.
3. Confirm the merge order in the exposure list and leave automatic alignment enabled unless you used a tripod for every frame.
4. Pick a tone mapping preset from the gallery on the right, then adjust exposure and saturation with the sliders until the preview looks right.
5. Switch to the brush tool if a specific area needs separate treatment, paint over it, and adjust only that selection.
6. Press Export, choose TIFF for further editing or JPEG for delivery, and confirm the file appears in your output folder.

## Common Tasks

**Merge a handheld bracket.** Drop the three to seven frames onto the main window, keep alignment and ghost removal on, and press the merge button. Review the result at full size before moving to tone mapping, since misalignment shows up first at the edges.

**Make an interior look natural.** Load the bracket, choose a neutral tone mapping preset from the gallery, and pull back the strength slider until window detail is visible without the room looking flat. The brush is useful for lifting a dark corner that the global settings leave behind.

**Batch a full day of shooting.** Open the batch panel, add the folders containing your bracketed sets, assign one preset to the whole queue, and start it. The program works through the list unattended and writes results to the output folder you set.

**Export for print or for another editor.** Use Export and choose TIFF with 16-bit depth when the image will go to a print workflow or into another retouching application. Choose JPEG at high quality when the file is headed straight to a client or a web gallery.

## FAQ

### Can HDR Projects 9 merge frames I shot handheld without a tripod?

Yes. Automatic alignment is on by default and compensates for the small shifts between handheld exposures. Very large movement between frames can still defeat it, so steady positioning helps.

### Does it open raw files from my camera?

It reads common raw formats from major camera makers alongside JPEG and TIFF. If a newly released camera model is not recognized, converting to TIFF with the manufacturer's software first is the usual workaround.

### Can I reuse the same tone mapping settings across many photos?

Yes. Save the settings as a preset and apply it in the batch panel to an entire folder of bracketed sets. This keeps a series of images from the same location visually consistent.

### What happens to moving people or branches between exposures?

Ghost removal detects areas that differ between frames and blends them so they do not appear as doubled edges or smears. It handles most everyday movement, though dense crowds may still need touch-up with the brush.

## Notes

Franzis HDR Projects 9 is a commercial product of Franzis Verlag GmbH. Windows is a trademark of Microsoft Corporation. Camera raw format support depends on the version and the manufacturers involved.