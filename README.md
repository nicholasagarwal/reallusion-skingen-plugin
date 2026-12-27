<h1 align="center">Reallusion Skingen Plugin - Character Skinning and Weight Transfer Tool for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-3fb950?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Reallusion Skingen Plugin, bone heat weighting, multi-mesh binding, weight map export, character rigging</i></p>

<p align="center"><img src="./assets/cover.png" alt="Reallusion Skingen Plugin on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Install Now</h2>

<p align="center">
  <a href="https://nicholasagarwal.github.io/reallusion-skingen-plugin/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## The user

A freelance character artist and rigger who has spent the last three years skinning props, garments, and full characters with Reallusion Skingen Plugin for small game studios and animation shorts.

## Opening question

> Q: What does a normal week look like with Reallusion Skingen Plugin?

Most weeks are a mix of new character binds and cleanup on older rigs. The Bone Heat Weighting solver handles maybe eighty percent of the first pass, then I spend the rest of the time fixing shoulders and hip creases by hand in the Weight Brush. Auto binding has saved me days of painting.

## On the workflow

> Q: How do you usually kick off a new character project?

I import the base mesh, line up the skeleton, and run Auto Bind with bone heat as the first pass. I set the falloff slightly lower than default on hands and head. That gives me a working skin in minutes, and I only step in where the solver clearly guessed wrong. It keeps the first hour productive.

> Q: What does the middle of a session look like?

That is where Multi-Mesh Binding earns its keep. Outerwear, hair cards, and accessories go into the same bind so they move with the body instead of floating. I then use the Weight Transfer tool to copy clean weights from a base body to layered garments, and touch up seams with the Weight Brush.

> Q: How do you finish and hand things off?

Before export I check every vertex with a quick weight normalize pass so nothing sums above one. Then I export weight maps as PNGs alongside the FBX. Rigging leads downstream love that, because they can audit a joint without opening my scene. It is a small step that prevents a lot of back and forth.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Auto Bind | worth it as a first pass, not a final answer |
| Bone Heat | best kept at defaults on clean topology |
| Weight Brush | worth learning early, no shortcuts |
| Weight Transfer | underrated for layered clothing |
| Weight Map Export | overrated unless the next artist asks |

## Closing question

> Q: What would you tell someone starting with Reallusion Skingen Plugin today?

Adopt one habit from day one: run Normalize Weights on the whole mesh before every export, not just at the end. Small drift accumulates through a long session, and normalizing on a schedule catches it early. It takes seconds and saves you from broken joints in the engine.

## Notes

Reallusion and Skingen Plugin are trademarks of their respective owners. This page reflects one practitioner's working experience; feature behavior and menu names can differ between plugin releases and host versions, so check the vendor documentation for your build.

<!-- m:f5b7d19de1 -->
