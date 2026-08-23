"""Deterministically generate Pixel Media Toolbox's original WAV assets."""

import math
import random
import struct
import wave
from pathlib import Path

RATE = 22_050
ROOT = Path(__file__).resolve().parents[1] / "public" / "audio"
ROOT.mkdir(parents=True, exist_ok=True)


def osc(kind, phase):
    phase %= 1.0
    if kind == "square":
        return 1.0 if phase < 0.5 else -1.0
    if kind == "triangle":
        return 4 * abs(phase - 0.5) - 1
    return math.sin(phase * math.tau)


def write_wav(name, samples):
    peak = max(max(abs(sample) for sample in samples), 1.0)
    with wave.open(str(ROOT / name), "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(RATE)
        frames = (struct.pack("<h", int(max(-1, min(1, sample / peak)) * 32_767)) for sample in samples)
        wav.writeframes(b"".join(frames))


def tone(freq, duration, kind="square", volume=0.22, attack=0.005, release=0.05, sweep=0):
    result = []
    total = max(1, int(duration * RATE))
    phase = 0.0
    for index in range(total):
        time = index / RATE
        phase += (freq + sweep * (index / total)) / RATE
        envelope = min(1, time / max(attack, 0.0001)) * min(1, (duration - time) / max(release, 0.0001))
        result.append(osc(kind, phase) * volume * max(0, envelope))
    return result


def sequence(notes, gap=0.008):
    output = []
    for note in notes:
        output += [0.0] * int(note[1] * RATE) if note[0] == 0 else tone(*note)
        output += [0.0] * int(gap * RATE)
    return output


SFX = {
    "hover.wav": [(660, 0.035, "triangle", 0.12, 0.002, 0.02, 80)],
    "click.wav": [(320, 0.045, "square", 0.16, 0.002, 0.025, -80)],
    "confirm.wav": [(520, 0.055, "triangle", 0.18, 0.003, 0.02, 0), (780, 0.08, "square", 0.13, 0.003, 0.04, 0)],
    "success.wav": [(523, 0.07, "triangle", 0.16, 0.003, 0.025, 0), (659, 0.07, "triangle", 0.16, 0.003, 0.025, 0), (784, 0.13, "square", 0.14, 0.004, 0.07, 0)],
    "error.wav": [(240, 0.1, "square", 0.13, 0.003, 0.04, -30), (175, 0.16, "square", 0.16, 0.003, 0.08, -40)],
    "warning.wav": [(440, 0.08, "triangle", 0.14, 0.003, 0.03, 0), (0, 0.04, "square", 0, 0, 0, 0), (440, 0.12, "triangle", 0.14, 0.003, 0.05, 0)],
    "job-start.wav": [(294, 0.06, "square", 0.12, 0.002, 0.025, 120), (440, 0.09, "triangle", 0.15, 0.003, 0.05, 80)],
    "job-complete.wav": [(392, 0.06, "triangle", 0.12, 0.003, 0.02, 0), (523, 0.06, "triangle", 0.12, 0.003, 0.02, 0), (659, 0.06, "triangle", 0.12, 0.003, 0.02, 0), (784, 0.16, "square", 0.12, 0.004, 0.08, 0)],
    "drop.wav": [(720, 0.045, "triangle", 0.13, 0.002, 0.02, -240), (360, 0.09, "square", 0.11, 0.002, 0.05, -80)],
}
for filename, notes in SFX.items():
    write_wav(filename, sequence(notes, 0.004))

NOTE = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def hz(note):
    if note == "-":
        return 0
    base = NOTE[note[0]] + (1 if "#" in note else 0)
    midi = (int(note[-1]) + 1) * 12 + base
    return 440 * 2 ** ((midi - 69) / 12)


def make_track(name, tempo, melody, bass, lead_kind, seed):
    random.seed(seed)
    beat = 60 / tempo
    steps = 16 * 16
    total = int(steps * beat / 4 * RATE)
    mix = [0.0] * total

    def add_voice(pattern, step_span, kind, volume, octave_dupe=False):
        for step in range(steps):
            note = pattern[(step // step_span) % len(pattern)]
            if note == "-":
                continue
            start = int(step * beat / 4 * RATE)
            duration = beat / 4 * step_span * 0.88
            frequency = hz(note)
            phase = 0.0
            for offset in range(min(int(duration * RATE), total - start)):
                time = offset / RATE
                phase += frequency / RATE
                envelope = min(1, time / 0.015) * min(1, (duration - time) / 0.07)
                value = osc(kind, phase) * volume * max(0, envelope)
                if octave_dupe:
                    value += osc("triangle", phase * 2) * volume * 0.18 * max(0, envelope)
                mix[start + offset] += value

    add_voice(melody, 1, lead_kind, 0.075, True)
    add_voice(bass, 4, "triangle", 0.11)
    add_voice([melody[index % len(melody)] for index in range(0, len(melody), 4)], 4, "square", 0.025)

    for step in range(steps):
        start = int(step * beat / 4 * RATE)
        if step % 4 == 0:
            for offset in range(min(int(0.08 * RATE), total - start)):
                time = offset / RATE
                mix[start + offset] += math.sin(math.tau * (95 - 45 * time / 0.08) * time) * 0.07 * (1 - time / 0.08)
        if step % 2 == 1:
            for offset in range(min(int(0.025 * RATE), total - start)):
                mix[start + offset] += (random.random() * 2 - 1) * 0.018 * (1 - offset / (0.025 * RATE))

    fade = min(int(0.08 * RATE), total // 4)
    for index in range(fade):
        amount = index / fade
        blended = mix[index] * amount + mix[-fade + index] * (1 - amount)
        mix[index] = blended
        mix[-fade + index] = blended
    write_wav(name, mix)


make_track("pixel-office.wav", 92, ["C5", "E5", "G5", "E5", "D5", "F5", "A5", "F5", "E5", "G5", "B5", "G5", "D5", "F5", "G5", "E5"], ["C3", "-", "A2", "-", "F2", "-", "G2", "-"], "triangle", 11)
make_track("midnight-terminal.wav", 78, ["A4", "C5", "E5", "C5", "G4", "B4", "D5", "B4", "F4", "A4", "C5", "A4", "E4", "G#4", "B4", "G#4"], ["A2", "-", "G2", "-", "F2", "-", "E2", "-"], "square", 23)
make_track("byte-cafe.wav", 104, ["F5", "A5", "C6", "A5", "E5", "G5", "B5", "G5", "D5", "F5", "A5", "F5", "C5", "E5", "G5", "E5"], ["F2", "-", "E2", "-", "D2", "-", "C2", "-"], "triangle", 37)
print(f"generated {len(list(ROOT.glob('*.wav')))} original WAV assets in {ROOT}")
