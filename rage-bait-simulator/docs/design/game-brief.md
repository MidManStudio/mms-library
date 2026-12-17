# Rage Bait Simulator: Game Brief

## Overview

A satirical action-obstacle simulator set in a sun-baked desert. A gullible
player follows escalating tasks from a smug politician, chasing the promised
reward of eternal salvation or Heaven while the rules and goalposts keep
changing.

## Tone and Presentation

- Render a 3D desert from an isometric-like top-down view by default.
- Use strong lighting, heat and dust feedback, and political signage.
- Billboards can carry propaganda, advertise traps, or point toward fake
  shortcuts. Drones project misleading directions or taunts.
- Side tasks can promise false rewards, including character-recustomization
  rewards that do not exist.

## Core Loop

1. Receive a supposedly holy or campaign task from the politician.
2. Cross an obstacle course and survive hazards while trying to complete it.
3. Encounter disruptive shifts from the default camera to first-person view.
4. Die to hazards, chaotic state changes, or accumulated disadvantages.
5. Revive into a reshuffled world and draft one card from a set of five.
6. Continue toward the promised Heaven as tasks escalate and the goalposts
   move.

## Camera

The default view is 3D isometric-like top-down. Specific triggers abruptly
switch to first-person to disrupt spatial awareness, obscure behind-the-back
or low-angle hazards, and amplify panic.

## Android Controls

The first target platform is Android. Player movement uses a virtual joystick
for ground-bound 360-degree steering. Right-side swipe or drag controls camera
look, and contextual buttons handle nearby actions.

## Character Sculpting and Animation

Character sculpting is part of the game and has intentional limits. Extreme or
poor proportions can affect hitboxes, balance, movement, snagging, and
visibility, with first-person moments making some consequences more noticeable.
Sculpting happens before a run; promises of re-customization during a run are
political bait rather than a real feature.

Use procedural, code-based jiggly animation rather than a traditional skeleton
or rig. The reference is the `com.midmanstudio.allthingsjiggle` package from
`unity-chem-sim`, cross-checked against `MidManStudio_Unity`; adapt relevant
spring-mass or soft-body behavior for Rust and Raylib rather than depending on
the Unity runtime.

## Hazards and Obstacle Course

- Sand dunes can reveal or pull out guns and turrets.
- Buried desert skeletons can come to life and rush the player.
- Exposure to the sun can overheat and harm an unprotected player.
- Hazards and rules can reshuffle, while rigged side tasks move the goalposts.

## Death and Card Draft

Death changes or reshuffles world state so runs cannot rely on memorizing a
fixed hazard pattern. On revival, present five cards: four stacking
disadvantages and one correct answer. Bad picks accumulate across lives,
compounding difficulty. Do not label the correct card plainly; political
propaganda should bait the player into choosing the wrong cards.
