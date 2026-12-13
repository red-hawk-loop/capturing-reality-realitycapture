<h1 align="center">Capturing Reality Realitycapture - Photogrammetry and 3D Reconstruction Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ffa500?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Capturing Reality Realitycapture - photogrammetry software, 3D mesh reconstruction, photo to 3D model, laser scan alignment</i></p>

<p align="center"><img src="./assets/cover.png" alt="Capturing Reality Realitycapture on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Download Button</h2>
​
<p align="center">
  <a href="https://red-hawk-loop.github.io/capturing-reality-realitycapture/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Capturing Reality Realitycapture

RealityCapture is photogrammetry and 3D reconstruction software from Capturing Reality (now part of Epic Games). It converts photographs and laser scans into textured 3D meshes, orthomosaics, and dense point clouds on Windows desktop workstations.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core x86-64 | 16 cores or more |
| RAM | 16 GB | 64 GB or more |
| GPU | DirectX 11, 4 GB VRAM | NVIDIA RTX, 8 GB VRAM or more |
| Storage | SSD with 50 GB free | NVMe SSD with 500 GB free |
| Input data | 20+ overlapping photos | 100+ photos or registered laser scans |

## Recipes

### Recipe 1: Build a textured mesh from a photo set

Turn an overlapping photo folder into a finished 3D model.

1. Open the Workflow tab and click Add Folder to import all source images.
2. Click Align Images, then wait for the camera poses to register.
3. Click Reconstruct, choose Mesh and Texture under the reconstruction settings, then confirm.
4. Use the Simplify tool on the mesh, then export via Export Model as OBJ or FBX.

**Gotcha:** Photos with under 60 percent overlap or motion blur fail alignment, so check the alignment report before reconstructing.

### Recipe 2: Combine drone photos with laser scans

Merge aerial imagery and terrestrial scans into one coordinate space.

1. Add the drone photos and the scan files (E57, PTX, or LAS) to the same project.
2. Under Alignment, enable Scan registration and set a target registration accuracy.
3. Run Align Images and inspect the alignment report for the residual error.
4. Reconstruct the mesh once both data sets share a consistent alignment.

**Gotcha:** Scans in a different coordinate system need a control point or GPS tie before alignment will converge.

### Recipe 3: Register images using control points
​
Force correct alignment when automatic matching drifts or fails.

1. Add images to the project, then open the Control Points panel.
2. Place three or more coded or manual control points on each image pair.
3. Enter the real-world coordinates for each control point in the table.
4. Rerun Align Images with control point constraints enabled.

**Gotcha:** Points placed on moving objects or shadow edges introduce error, so mark only rigid, textured features.

### Recipe 4: Produce a georeferenced orthomosaic

Generate a flat, map-ready image from aligned aerial photos.

1. Align the aerial image set with GPS or GCP data loaded.
2. Open the Ortho tab and select the reconstruction to project.
3. Set output resolution and choose the projection from the coordinate system list.
4. Click Create Ortho and export as GeoTIFF.

**Gotcha:** Ortho output inherits the alignment error, so confirm georeferencing in the alignment report first.

### Recipe 5: Decimate and texture a high-density mesh

Reduce mesh size for real-time use without losing visual quality.
​
1. Open the Reconstruct tab and select the existing mesh model.
2. Click Simplify Mesh and target a triangle count or percentage.
3. Run Texture with a color or UV atlas source.
4. Export as glTF or FBX and verify the result in a viewer.

**Gotcha:** Over-aggressive decimation collapses thin features and UV seams, so simplify in stages and retexture after each pass.

### Recipe 6: Export a dense point cloud for CAD

Send measured geometry into downstream modeling tools.

1. Align images and run Reconstruct in Point Cloud mode.
2. Use Tools, then Filter to remove noise and stray points.
3. Crop to the region of interest with the selection tools.
4. Export via Export Model as LAS, PLY, or E57 with the desired coordinate system.

**Gotcha:** Point cloud export can be very large, so decimate or tile the cloud before handing it to another application.

## FAQ

### Can RealityCapture process laser scans without any photographs?
Yes. Scans from terrestrial or handheld devices can be registered and meshed on their own, though mixing scans with photos usually improves texture quality.

### What file formats can RealityCapture import for photogrammetry?
JPEG, TIFF, PNG, and RAW-derived images are supported, alongside scan formats such as E57, PTX, LAS, and XYZ for combined workflows.
​
### Does RealityCapture need a GPU to reconstruct meshes?
A DirectX 11 GPU is required for the main pipeline; NVIDIA RTX cards accelerate dense reconstruction and texturing substantially, but the software runs without CUDA-only hardware.

### How does RealityCapture license activation work on Windows?
Licensing runs through the Epic Games ecosystem or a legacy Capturing Reality license key, activated once per machine and bound to the workstation hardware.

## Notes

RealityCapture and Capturing Reality are trademarks of Epic Games, Inc. Screens, menus, and file support may change between releases; consult the vendor documentation for the exact version you run on Windows 10 or 11.

<!-- m:f1a1928cc2 -->
