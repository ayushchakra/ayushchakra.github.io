---
name: Hand Signal Detection for AR
domain: Human–Computer Interaction
year: 2021–2022
tools: [EMG, OpenBCI, Nearest Neighbors, Unity, Neuropype, Magic Leap]
image: 
description: A real-time EMG classifier that recognizes a user's hand signals and triggers responses on a Magic Leap AR headset, built in Olin's Human Augmentation Laboratory.
---

<!-- TODO: add the setup photo and more detail -->

## Project Overview

During my first year at Olin, I joined the Human Augmentation Laboratory (advised by Professor Sam Michalka), which is investigating how augmented reality can be integrated into daily life. Towards this goal, I was tasked with developing a proof-of-concept system that can analyze a user's hand signals and trigger a corresponding response on a Magic Leap augmented reality headset. The project is split into two main phases: backend training and real-time classification.

## Backend Training

In order to classify hand signals in real time, we needed to develop a large dataset and train a backend machine learning model. This was done by extracting electromyography (EMG) data from the hands of three different individuals using a [Cyton Biosensing Board from OpenBCI](https://shop.openbci.com/products/cyton-biosensing-board-8-channel) and the accompanying GUI.

The 8-channel EMG sensing pins were connected to various locations along the user's forearm, with a ground connection at the user's elbow. This setup was chosen as I expected no muscular activation associated with a given hand signal at the elbow, so it provides a reliable reference point to compare each EMG channel to in order to isolate the muscular signal.

I designed and implemented the backend EMG signal classifier, with data pre-processing and a nearest neighbor algorithm to classify hand signals.

## Real-Time Classification

The 8-channel EMG sensor was integrated with the headset so that a user's hand signals modify visual stimuli on the Magic Leap in real time, enabling seamless hands-free interaction.
