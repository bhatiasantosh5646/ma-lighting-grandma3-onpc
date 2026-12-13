<h1 align="center">Ma Lighting Grandma3 Onpc - Lighting Control Console Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-06b6d4?style=flat&labelColor=24292e" alt="Release v1.0"></p>
​
<p align="center"><i>Ma Lighting Grandma3 Onpc - lighting console software, virtual faders, multi-touch programming, DMX control</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ma Lighting Grandma3 Onpc on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://bhatiasantosh5646.github.io/ma-lighting-grandma3-onpc/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ma Lighting Grandma3 Onpc

MA Lighting grandMA3 onPC is the Windows desktop edition of the grandMA3 lighting control platform by MA Lighting. It provides the full console feature set on a PC, including multi-touch programming, virtual faders, and support for DMX output via MA hardware nodes.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i5 | Intel Core i7 or better |
| RAM | 8 GB | 16 GB |
| GPU | DirectX 11 compatible | Dedicated GPU with 4 GB VRAM |
| Storage | 20 GB free space | SSD with 40 GB free space |
| Network | Gigabit Ethernet for MA nodes | Dedicated NIC for sACN and Art-Net |

## Recipes

### Recipe 1: Patch a Fixture to a DMX Address

Assign a moving head profile and address it so it responds to console output.

1. Open the Patch menu and select Add Fixture.
2. Choose the manufacturer and fixture profile from the library.
3. Set the universe and starting DMX address.
4. Press Please to confirm the patch entry.

**Gotcha:** Overlapping addresses silently produce unexpected output, so check the address preview before confirming.

### Recipe 2: Record a Cue onto an Executor

Store a live look as a cue on a fader executor for playback.

1. Set the desired look using the programmer.
2. Press Store, then tap the target executor fader.
3. Choose Cue Only or normal store mode in the dialog.
4. Clear the programmer and raise the fader to test.

**Gotcha:** Leaving programming values active in the programmer can overwrite other executors during playback.

### Recipe 3: Create a Multi-Touch Group Selection

Group fixtures for quick multi-touch selection on the touchscreen.

1. Select the fixtures in the Fixture View.
2. Press Store, then tap an empty group pool slot.
3. Label the group using the on-screen keyboard.
4. Tap the group to recall it and verify selection.

**Gotcha:** Groups update dynamically, so re-recording is needed if fixture order matters for effects.

### Recipe 4: Program a Color Effect with Phasing

Build a phased color chase across a group of fixtures.

1. Apply a color preset to the selected group.
2. Open the Effects editor and choose a color effect.
3. Adjust the phase and wing settings for the spread.
4. Store the result onto an executor.

**Gotcha:** Phase width interacts with group order, so reorder the group before storing if the wave runs the wrong way.

### Recipe 5: Connect an onPC Session to a Node

Join a session so virtual faders drive real DMX output.

1. Open the Session menu and create or join a session.
2. Assign the correct network interface in Network Settings.
3. Connect the MA node on the same subnet.
4. Verify DMX universes appear in the DMX sheet.

**Gotcha:** Firewall rules on Windows often block session discovery, so allow the application through before troubleshooting further.

### Recipe 6: Save and Export the Show File

Back up the show and export a copy for transfer to another system.

1. Open the Backup menu and choose Save Show.
2. Name the show file and pick a destination folder.
3. Use Export to write a copy to a USB drive.
4. Confirm the file appears in the show list on reload.

**Gotcha:** Show files are version-specific, so exporting to an older grandMA3 version can drop newer object types.

## FAQ

### Does grandMA3 onPC output DMX without extra hardware?
No, DMX output requires a licensed MA hardware node or interface on the network.

### Can I run grandMA3 onPC on a laptop without a touchscreen?
Yes, but multi-touch programming benefits from a touch display or a mouse mapped to touch gestures.
​
### How many universes can onPC control?
The universe count depends on the connected MA hardware and its license level.

### Can I share a show file between onPC and a grandMA3 console?
Yes, show files transfer between onPC and console when both run compatible software versions.

## Notes

grandMA3 and MA Lighting are trademarks of MA Lighting Technology GmbH. This page is an independent informational reference and is not affiliated with or endorsed by MA Lighting.

<!-- m:d3bd0d4670 -->
