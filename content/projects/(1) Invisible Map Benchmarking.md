---
name: Invisible Map Benchmarking
domain: Assistive Technology
year: 2022
tools: [Python, C, Swift]
image: https://imgur.com/IEN27GP.png
description: I had the chance to work as a researcher in OCCaM lab, where I helped create a benchmarking system to quantitatively evaluate a backend map generation system in order to guide future work and design decisions.
---

# Invisible Map Benchmarking

During the summer of 2022, I had the opportunity to work as a Research Assistant in the Olin College Crowdsourcing and Machine Learning Laboratory. One of my biggest tasks for the summer was creating a benchmarking system to quantitatively assess the accuracy of maps generated through the Invisible Map Backend System. 

## Invisible Map Overview
Invisible Map is an iOS app intended to help individuals who are visually impaired or blind navigate indoor spaces. To generate a map, users place AprilTags (similar to QR codes) throughout their space. Then, users walk through the space, scanning AprilTags and specifying notable locations in the space. While scanning, the app tracks the user's phone position to map out walkable areas and their position relative to the AprilTags. Then, the scanned data is sent to a backend server, where global positions of each feature of the map is calculated. The backend also optimizes the map as there are two main errors associated with the scanned data: odometry drift (errors associated with tracking the user's location over time) and tag detection inacuracy (errors calculating the tag's position and orientation relative to the user). Once processed, any user can load in the map and select any location to navigate to. During navigation, users scan AprilTags to localize themselves in the space. You can find a demo of the app's navigation [here](https://www.youtube.com/watch?v=EtkTXlaSYac). <!-- TODO: update with new demo video URL -->

In the past, there was no infrastructure to quantitatively assess map accuracy and, in particular, the optimized position of the AprilTags as there was no easily accessible ground truth data about their position, nor the support for integrating ground truth data with the backend system, which is what motivated my work.

## Obtaining Ground Truth Data
Previously, past members attempted several different methods to obtaining ground truth data, which varied from manually measuring AprilTag positions to using a floor plan to calculate their distances. However, none of this systems produced reliable data. As a result, two of my peers and I began researching other methods for obtaining ground truth data, which is when we found [rtabmap](http://introlab.github.io/rtabmap/). RTABMap is an open source mobile and desktop application that can be used to generate 3D point clouds of indoor spaces. An example point cloud is shown below:

![Sample RTABMap Point Cloud](https://i.imgur.com/6dOJEqJ.png)

Most importantly to us, the application has support for scanning AprilTags and recording their position in the 3D map. With a few modifications to the codebase, I was able to add functionality to exporting the position and orientation of each AprilTag in the global reference frame (relative to the position of the phone when the app is started) once a scan has finished. This allowed us to generate ground truth data on the position of AprilTags in our testing environment.

## Adding Backend Support for Ground Truth Data
Our next step was to add support for assessing how each generated map compared to ground truth data. This involved searching for a ground truth dataset every time a scanned dataset is being processed. If found, we added a step to the backend workflow that calculates a ground truth metric, which corresponds to how much the generated map's april tags vary positionally and orientationally from the ground truth data. We had to create a ground truth metric instead of simply computing the positional difference between corresponding tags because the two datasets were in two different reference frames. The ground truth metric is calculated by anchoring both datasets to corresponding tags and averaging the distance between each other tag. This is done using all the tags in the dataset as the anchor tag and averaging those values to yield the ground truth metric. 

We also created visualizations that show us how well the optimization adjusts the tags (whether they are moved towards or away from the ground truth tag position). An example of such visualization is shown below:

![Sample Ground Truth Visualization](https://imgur.com/tdXC6Bx.png)

<!-- TODO: add the final presentation video URL, then uncomment:
For more information about our summer work, check out our [final presentation](URL)!
-->

<!-- TODO: embed IM final presentation video here -->

## What came next

The pseudo ground truth metric we planned became the **shift metric**, which I designed. It quantifies how much the pose-marker graph shifts each time a user re-localizes, based on the intuition that navigation feels smooth when the map doesn't jump around during a session. Using it, I ran a parameter sweep over the graph optimization to select the hyperparameters that produced the most stable maps, without needing ground truth data.

We presented the work to the MassRobotics community and published it at an IROS 2023 workshop. The system has since been deployed in Olin's academic center and in the homes of two blind or visually impaired users.

## Publication

This work contributed to our paper at IROS 2023:

P. Ruvolo, **A. Chakraborty**, R. Dave, R. Li, D. Mazza, X. Shen, R. Siddique, and K. Suresh. "The Invisible Map: Visual-Inertial SLAM with Fiducial Markers for Smartphone-based Indoor Navigation." *International Conference on Intelligent Robots and Systems (IROS), Closing the Loop on Localization Workshop*, 2023.
