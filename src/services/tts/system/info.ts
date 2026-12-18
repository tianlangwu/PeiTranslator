import { osType } from '../../../utils/env';

export const info = {
    name: 'system_tts',
    // Show the OS logo (logo/Darwin.svg, logo/Windows_NT.svg, logo/Linux.svg).
    // A getter, because osType is only set after initEnv() runs.
    get icon() {
        return `logo/${osType}.svg`;
    },
};

// pot language key -> BCP 47 tag used to pick a system voice
export enum Language {
    zh_cn = 'zh-CN',
    zh_tw = 'zh-TW',
    yue = 'zh-HK',
    ja = 'ja-JP',
    en = 'en-US',
    ko = 'ko-KR',
    fr = 'fr-FR',
    es = 'es-ES',
    ru = 'ru-RU',
    de = 'de-DE',
    it = 'it-IT',
    tr = 'tr-TR',
    pt_pt = 'pt-PT',
    pt_br = 'pt-BR',
    vi = 'vi-VN',
    id = 'id-ID',
    th = 'th-TH',
    ms = 'ms-MY',
    ar = 'ar-SA',
    hi = 'hi-IN',
    km = 'km-KH',
    nb_no = 'nb-NO',
    nn_no = 'nb-NO',
    fa = 'fa-IR',
    sv = 'sv-SE',
    pl = 'pl-PL',
    nl = 'nl-NL',
    uk = 'uk-UA',
    he = 'he-IL',
}
