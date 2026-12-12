<h1 align="center">SDR - Software-Defined Radio Signal Tuner for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7e57c2?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>SDR - spectrum analyzer, RF demodulation, SDR receiver, IQ recording</i></p>

<p align="center"><img src="./assets/cover.png" alt="SDR on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Install Wizard for Windows</h2>

<p align="center">
  <a href="https://jrao39.github.io/sdr/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About SDR

SDR is a Windows desktop application for tuning and demodulating live radio frequency signals across multiple bands using software-defined radio hardware. It provides spectrum display, demodulation modes, and IQ capture for hobbyists and RF engineers working with common SDR devices.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | DirectX 11 capable GPU | Discrete GPU, USB 3.0 port |
| Storage | 500 MB free space | 20 GB SSD for IQ recordings |
| Hardware | One supported SDR receiver | SDR with 2+ MHz bandwidth |

## Recipes

### Recipe 1: Tune and demodulate an FM broadcast station

Lock onto a local FM station and hear it through your speakers.

1. Connect your SDR receiver and open the **Device** menu, then select your hardware.
2. Set the center frequency to the station's frequency and raise the gain slider.
3. Click the **FM** demodulation button in the mode selector.
4. Drag the tuning cursor onto the station peak and adjust the squelch until audio is clear.

**Gotcha:** Setting gain too high clips the tuner and smears the spectrum, so back off until the noise floor drops.

### Recipe 2: Capture an IQ recording for later analysis

Save raw samples so you can replay a signal without the receiver attached.

1. Tune to the frequency range you want to record and set bandwidth in the **Bandwidth** control.
2. Open **File > Record IQ** and choose a destination folder.
3. Pick the sample format and file size limit, then click **Start**.
4. Stop the recording with **Stop** and verify the file appears in the browser pane.

**Gotcha:** IQ files grow fast, roughly 2 GB per minute at 2 MHz, so keep a large free drive ready.

### Recipe 3: Decode an APRS packet on 2 meters

Receive and read APRS position packets from nearby stations.

1. Set the center frequency to 144.390 MHz and select **NFM** demodulation.
2. Open **Tools > APRS Decoder** and enable it.
3. Wait for a burst, then confirm decoded callsigns appear in the packet table.
4. Right-click a decoded station to copy coordinates to the clipboard.

**Gotcha:** APRS needs tight frequency accuracy, so calibrate your receiver's ppm offset first if packets fail to decode.

### Recipe 4: Set up a frequency scanner across a band

Sweep a band automatically and pause on active channels.

1. Open **View > Scanner** and define a range from start to stop frequency.
2. Set step size and dwell time to match the band plan you are scanning.
3. Add a squelch threshold so the scanner pauses only on real signals.
4. Click **Run** and watch the scan list log active frequencies.

**Gotcha:** A step size narrower than the signal bandwidth causes the scanner to lock twice on the same transmission.
​
### Recipe 5: Replay a saved IQ file offline

Load a recording and demodulate it without any radio plugged in.

1. Disconnect or ignore the live device and open **File > Open IQ**.
2. Select the file and confirm sample rate and format when prompted.
3. Choose the demodulation mode used during the original capture.
4. Drag the playback cursor to inspect different parts of the recording.

**Gotcha:** Wrong sample rate settings produce distorted or silent audio, so match the rate used at capture time.

### Recipe 6: Export a spectrum snapshot as an image

Save a clean screenshot of the current spectrum for a report or forum post.

1. Tune to the signal and let the waterfall settle for a few seconds.
2. Open **View > Spectrum Settings** and freeze the display.
3. Add labels or markers if you need to annotate the peak.
4. Choose **File > Export Snapshot** and save as PNG.

**Gotcha:** Exporting while the display is live captures a moving frame, so freeze the waterfall first.

## FAQ

### Which SDR receivers does SDR support on Windows?

SDR works with common USB receivers that expose a supported driver interface, including RTL-SDR, Airspy, and SDRplay families. Check the device menu after connecting hardware to confirm detection.
​
### Can I run multiple receivers at the same time?

Yes, SDR can open more than one device instance if each receiver has a unique serial or port. Bandwidth and CPU load grow with each active stream.

### What file formats does SDR use for IQ recordings?

Recordings are written as raw IQ files with a companion header describing sample rate and format. WAV-wrapped IQ is also supported for interoperability with other tools.

### Does SDR support scheduled or timed recordings?

Yes, the scheduler under **Tools > Scheduler** lets you start and stop IQ captures at set times. Keep the application running and the receiver connected for timed jobs to fire.

## Notes

SDR is an independent software project. RTL-SDR, Airspy, SDRplay, and Windows are trademarks of their respective owners. Hardware support and feature availability depend on the connected receiver and installed driver version.

<!-- m:77596a2ce2 -->
