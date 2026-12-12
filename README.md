<h1 align="center">Picoscope 7 - Mixed Signal Oscilloscope Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-7c3aed?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Picoscope 7 - oscilloscope software, serial decoding, spectrum analysis, mixed signal capture</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Picoscope 7 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows 10/11 Download</h2>

<p align="center">
  <a href="https://chinedug2008.github.io/picoscope-7/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Picoscope 7

Picoscope 7 is the Windows oscilloscope application from Pico Technology for PicoScope hardware. It captures analog and digital channels, measures signals, decodes serial buses, and performs spectrum analysis from a single workspace.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 16 GB |
| GPU | DirectX 11 capable | DirectX 12 capable, 2 GB VRAM |
| Storage | 1 GB free | 5 GB free SSD |
| Hardware | One supported PicoScope device | PicoScope with USB 3.0 connection |

## Recipes

### Recipe 1: Capture a single-shot waveform on a rising edge

Trigger once on an edge and hold the capture for inspection.

1. Connect the probe to the channel input and open the Channel A panel to set the vertical range.
2. In the Trigger panel choose Edge, select Channel A, and set the level within the waveform amplitude.
3. Set the trigger mode to Single and click Run so the scope arms and waits.
4. After the capture completes, use the time and voltage cursors to read the edge timing.

**Gotcha:** If the trigger level sits outside the signal swing the scope never fires, so check the range before assuming a fault.

### Recipe 2: Decode an I2C bus from two channels

Turn captured clock and data lines into readable transactions.

1. Assign Channel A to SCL and Channel B to SDA, then capture a burst at a suitable time base.
2. Open the Serial Decoding panel, add a decoder, and select I2C.
3. Map SCL to Channel A and SDA to Channel B, then set the address format.
4. Stop the capture and read the decoded packets in the table beneath the waveform.

**Gotcha:** The decoder needs at least one full transaction in the buffer, so increase the capture depth if packets are truncated.

### Recipe 3: Build a spectrum view of a switching supply

Move from time domain to frequency domain on a live signal.

1. Capture the switching node on Channel A with the probe set to the correct attenuation.
2. Open the Spectrum view and enable it for Channel A.
3. Set the window function and span to cover the switching frequency and its harmonics.
4. Adjust the vertical scale to bring harmonic peaks into view and place a marker on the fundamental.

**Gotcha:** A too-short time window smears the frequency bins, so raise the sample count for finer resolution.
​
### Recipe 4: Save and reload a captured session

Persist a capture so it can be reopened later.
​
1. Capture the waveform and stop the scope.
2. Use File > Save As and choose the native PicoScope data format to keep settings with the samples.
3. To export for reporting, choose CSV and select the channels and time range.
4. Reopen the saved file with File > Open to restore the buffer and view settings.

**Gotcha:** CSV export of a deep buffer produces very large files, so trim the time range before exporting.

### Recipe 5: Set up a mask test on a repetitive pulse

Flag any pulse that deviates from an expected envelope.

1. Capture a stable reference pulse train on Channel A.
2. Open the Mask Limit Test tool and generate a mask from the current waveform.
3. Set the mask tolerance and choose to stop or count on a failure.
4. Run continuously and watch the failure counter for out-of-envelope pulses.

**Gotcha:** A drifting time base or jittering source causes false mask hits, so stabilize the trigger first.

### Recipe 6: Correlate digital and analog channels

View logic transitions alongside the analog signal that drives them.

1. Connect the digital lines to the device's digital port and enable the digital channels.
2. Capture the analog channel and digital channels together at a shared time base.
3. Add a serial decoder if the digital lines carry a protocol, then map the pins.
4. Use cursors across the analog edge and the corresponding digital transition to measure delay.

**Gotcha:** Digital and analog channels share one sample buffer, so enabling many digital lines reduces available depth per channel.

## FAQ

### Which serial protocols can Picoscope 7 decode?

The Serial Decoding panel includes decoders for common buses such as I2C, SPI, UART, CAN, LIN, and several others, and each decoder is mapped to specific channel inputs.

### Can I run Picoscope 7 without a connected device?

The application opens in demo mode when no PicoScope hardware is attached, which lets you explore menus and capture simulated signals.

### Does Picoscope 7 support deep memory captures?

Yes, depth depends on the connected device, and the capture depth setting controls how many samples are stored per channel.

### How do I share a capture with a colleague who lacks the software?

Export the buffer to CSV or save a screenshot from the File menu, both of which open in common tools without PicoScope installed.

## Notes

Picoscope 7 and PicoScope are products of Pico Technology. Windows is a trademark of Microsoft. Feature availability and device support depend on the specific PicoScope model and the installed software release.

<!-- m:3753ffdd19 -->
