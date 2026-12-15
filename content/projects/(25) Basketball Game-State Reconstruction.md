---
name: Basketball Game-State Reconstruction
domain: Assistive Technology
year: 2026
tools: [RF-DETR, YOLOv11-pose, Homography, Kalman Filter, Multi-Object Tracking]
image: 
description: A computer vision pipeline that turns single-camera basketball footage into a game state for a haptic tablet, making live games accessible to blind and low-vision fans. Stanford CS231N final project.
---

<!-- TODO: add a sample minimap/output image and final results -->

*Stanford CS231N (Deep Learning for Computer Vision) final project, Spring 2026, with Aronima Dass and Haoran Qi.*

## My contributions

I built two of the pipeline's stages: **court keypoint extraction**, which locates 33 court landmarks in each frame with a YOLOv11-pose model so the system can map image pixels to court coordinates, and **player tracking** with CourtSort, described below.

## Motivation

Live basketball is experienced primarily through vision, which makes it largely inaccessible to the estimated 2.2 billion people worldwide with visual impairments. Our goal was to turn a game into something that can be *felt*: a structured representation of what's happening on the court, displayed non-visually on a haptic tablet.

## What it does

From a single fixed tactical-camera video stream, the pipeline produces:

- **A top-down court minimap** with player and ball positions in metric court coordinates at 30 fps
- **Per-player labels** for team and jersey number
- **A timestamped event stream** of passes, shot attempts, makes, and rebounds

## How it works

The pipeline chains six stages:

1. **Detection:** RF-DETR detects players, the ball, referees, rims, and jersey numbers in a single pass.
2. **Court keypoints:** a YOLOv11-pose model locates 33 court landmarks in each frame.
3. **Homography:** per-frame estimation maps image pixels to real court coordinates.
4. **Tracking:** CourtSort follows each player across frames (see below).
5. **Team and jersey identification:** color clustering assigns teams, and OCR reads jersey numbers.
6. **Events:** a training-free geometric possession state machine detects passes, shots, and rebounds from court geometry.

## CourtSort

The project's central technical contribution is **CourtSort**, a SORT-style tracker whose Kalman filter state lives in *court metres* rather than image pixels, with Hungarian assignment on physical distance. Because player speeds are bounded by biomechanics regardless of how far they are from the camera, this gives a perspective-invariant motion prior that reduces identity switches when players overlap, such as in a crowded paint during a pick-and-roll or rebound.

We evaluated tracking on the TeamTrack basketball benchmark (HOTA, MOTA, IDF1), with ablations on tracking coordinate space, the court keypoint detector, and jersey OCR aggregation.
