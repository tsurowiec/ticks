// C5, E5 and G5, in hertz
const notes = [523.25, 659.25, 783.99];

const noteGap = 0.11;
const noteLength = 0.19;
const volume = 0.15;

let audio: AudioContext | undefined;

export function playCompleteSound() {
    play(notes);
}

export function playReopenSound() {
    play(notes.toReversed());
}

/** Call this from a click, since browsers block sound that the user didn't start. */
function play(frequencies: number[]) {
    audio ??= new AudioContext();

    // Mobile browsers suspend audio while the app is in the background...
    if (audio.state !== 'running') {
        void audio.resume().catch(() => {});
    }

    for (const [index, frequency] of frequencies.entries()) {
        const start = audio.currentTime + index * noteGap;
        const oscillator = audio.createOscillator();
        const gain = audio.createGain();

        oscillator.type = 'sine';
        oscillator.frequency.value = frequency;

        // Fade in and out, because a sudden start or stop clicks...
        gain.gain.setValueAtTime(0, start);
        gain.gain.linearRampToValueAtTime(volume, start + 0.01);
        gain.gain.exponentialRampToValueAtTime(0.001, start + noteLength);

        oscillator.connect(gain).connect(audio.destination);
        oscillator.start(start);
        oscillator.stop(start + noteLength);
    }
}
