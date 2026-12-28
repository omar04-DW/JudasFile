// Every sound is computed, there is no audio file.

let audio = null;

function start() {
  audio ??= new AudioContext();
  if (audio.state === "suspended") audio.resume();
  return audio;
}
// Browsers only allow sound after a first gesture.
addEventListener("pointerdown", start, { once: true });

function tone({ from, to = from, at = 0, length, loud, type = "sine" }) {
  const [now, wave, volume] = [audio.currentTime + at, audio.createOscillator(), audio.createGain()];
  wave.type = type;
  wave.frequency.setValueAtTime(from, now);
  wave.frequency.exponentialRampToValueAtTime(to, now + length);
  volume.gain.setValueAtTime(0.0001, now);
  volume.gain.exponentialRampToValueAtTime(loud, now + 0.008);
  volume.gain.exponentialRampToValueAtTime(0.0001, now + length);
  wave.connect(volume).connect(audio.destination);
  wave.start(now);
  wave.stop(now + length);
}

function water(at, length, loud, low) {
  const buffer = audio.createBuffer(1, audio.sampleRate * length, audio.sampleRate);
  const data = buffer.getChannelData(0);
  for (let index = 0; index < data.length; index++) data[index] = (Math.random() * 2 - 1) * (1 - index / data.length) ** 2;
  const [source, filter, volume] = [audio.createBufferSource(), audio.createBiquadFilter(), audio.createGain()];
  source.buffer = buffer;
  filter.type = "lowpass";
  filter.frequency.value = low;
  volume.gain.value = loud;
  source.connect(filter).connect(volume).connect(audio.destination);
  source.start(audio.currentTime + at);
}

const SOUNDS = {
  /** The jaws: a heavy blow, then steel that keeps ringing. */
  bite() {
    water(0, 0.5, 0.5, 700);
    tone({ from: 120, to: 38, length: 0.5, loud: 0.5 });
    for (const [pitch, loud] of [[523, 0.05], [811, 0.035], [1307, 0.025]]) tone({ from: pitch, to: pitch * 0.985, length: 1.3, loud, type: "triangle" });
  },
  /** A sonar: the decoys are awake. */
  ready() {
    tone({ from: 980, to: 940, length: 1.1, loud: 0.07 });
    tone({ from: 980, to: 940, at: 0.34, length: 0.9, loud: 0.02 });
  },
  free() {
    for (let index = 0; index < 6; index++) tone({ from: 240 + index * 60, to: 520 + index * 90, at: index * 0.07, length: 0.12, loud: 0.04 });
  },
};

export function play(name, allowed) {
  if (!allowed || !audio || audio.state !== "running") return;
  SOUNDS[name]();
}
