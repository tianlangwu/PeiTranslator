// System TTS: speaks with the voices installed in the OS, through the
// webview's Web Speech API (WKWebView on macOS, WebView2 on Windows).
// No server and no API key. It plays the sound itself, so tts() returns
// null instead of audio data (useVoice skips null).

function getSynth() {
    const synth = window.speechSynthesis;
    if (!synth || typeof SpeechSynthesisUtterance === 'undefined') {
        throw new Error('System TTS is not supported on this system');
    }
    return synth;
}

// WebView2 (Chromium) fills the voice list a moment after start-up,
// so wait for 'voiceschanged' (at most 1 second) if it is still empty.
function loadVoices(synth) {
    const voices = synth.getVoices();
    if (voices.length > 0) {
        return Promise.resolve(voices);
    }
    return new Promise((resolve) => {
        const done = () => {
            clearTimeout(timer);
            synth.removeEventListener('voiceschanged', done);
            resolve(synth.getVoices());
        };
        const timer = setTimeout(done, 1000);
        synth.addEventListener('voiceschanged', done);
    });
}

function findVoice(voices, lang) {
    const normalize = (tag) => tag.replace('_', '-').toLowerCase();
    const target = normalize(lang);
    const base = target.split('-')[0];
    // Same language and region first (zh-TW), then same language (zh)
    return (
        voices.find((v) => normalize(v.lang) === target) ?? voices.find((v) => normalize(v.lang).split('-')[0] === base)
    );
}

export async function checkAvailable() {
    const voices = await loadVoices(getSynth());
    if (voices.length === 0) {
        throw new Error('No system voice is installed');
    }
}

export async function tts(text, lang, options = {}) {
    const { config = {} } = options;
    const synth = getSynth();

    // Click the speak button again while speaking: stop
    if (synth.speaking) {
        synth.cancel();
        return null;
    }

    const voice = findVoice(await loadVoices(synth), lang);
    if (!voice) {
        throw new Error(`No system voice is installed for ${lang}`);
    }

    const utterance = new SpeechSynthesisUtterance(text);
    utterance.voice = voice;
    utterance.lang = voice.lang;
    const rate = Number(config.rate);
    utterance.rate = rate >= 0.5 && rate <= 2 ? rate : 1;
    synth.speak(utterance);
    return null;
}

export * from './Config';
export * from './info';
