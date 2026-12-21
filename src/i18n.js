const STRINGS = {
  it: {
    'nav.live': 'Dirette',
    'nav.search': 'Cerca',
    'nav.downloads': 'Download',
    'nav.settings': 'Impostazioni',

    'live.reload': 'Aggiorna',
    'live.loading': 'Carico i canali…',
    'live.none': 'Nessun canale trovato.',
    'live.opening': 'Apro {0}…',

    'search.ph': 'Cerca un programma, una serie, un film, un podcast…',
    'search.hint': 'La ricerca avviene sul tuo computer: a Rai non arriva cosa cerchi. Per i podcast vengono poi caricate le copertine dei risultati.',
    'search.tv': 'Programmi TV',
    'search.pod': 'Podcast',
    'search.none': 'Niente.',

    'prog.back': '← Indietro',
    'prog.loading': 'Carico…',
    'prog.noEpisodes': 'Nessun episodio disponibile.',
    'prog.empty': 'Vuoto.',
    'ep.season': 'St',
    'ep.episode': 'Ep',
    'ep.watch': 'Guarda',
    'ep.listen': 'Ascolta',
    'ep.download': 'Scarica',
    'drm': 'Contenuto protetto (DRM), non supportato.',

    'dl.loading': 'Carico…',
    'dl.error': 'Errore',
    'dl.duration': 'Durata {0}',
    'dl.audioOnly': 'Solo audio, salvato in MP3.',
    'dl.quality': 'Qualità',
    'dl.best': 'Migliore disponibile',
    'dl.what': 'Cosa scaricare',
    'dl.all': 'Tutto',
    'dl.part': 'Solo un pezzo',
    'dl.from': 'Da',
    'dl.to': 'A',
    'dl.endPh': 'fine',
    'dl.cutHint': 'Il taglio è preciso al secondo: ffmpeg ricodifica il pezzo, quindi ci mette di più.',
    'dl.subs': 'Sottotitoli',
    'dl.close': 'Chiudi',
    'dl.go': 'Scarica',
    'dl.added': 'Aggiunto ai download',

    'jobs.none': 'Nessun download.',
    'jobs.cancel': 'Annulla',
    'status.queued': 'in coda',
    'status.running': 'in corso',
    'status.processing': 'elaborazione',
    'status.done': 'completato',
    'status.error': 'errore',
    'status.cancelled': 'annullato',

    'set.dir': 'Cartella download',
    'set.pick': 'Scegli',
    'set.pickTitle': 'Cartella dei download',
    'set.auto': 'vuoto = automatico',
    'set.proxy': 'Proxy',
    'set.proxyPh': 'http://host:porta oppure socks5://host:porta',
    'set.parallel': 'Download in parallelo',
    'set.subs': 'Scarica i sottotitoli quando ci sono',
    'set.lang': 'Lingua',
    'set.theme': 'Tema',
    'set.dark': 'Scuro',
    'set.light': 'Chiaro',
    'set.save': 'Salva',
    'set.saved': 'Salvato',
    'set.check': 'Verifica componenti',
    'set.checking': 'Controllo…',
    'set.reinstall': 'Riscarica / aggiorna',
    'set.hint1': 'yt-dlp, ffmpeg e mpv vengono scaricati da soli al primo avvio dalle loro release ufficiali su GitHub. Se lasci i campi vuoti l\'app usa quelli. "Riscarica" serve soprattutto ad aggiornare yt-dlp quando Rai cambia qualcosa.',
    'set.hint2': 'Il numero di download in parallelo si applica al prossimo avvio. Con un proxy SOCKS i download funzionano, la riproduzione no (mpv non lo supporta).',

    'setup.checking': 'controllo…',
    'setup.downloading': 'scarico',
    'setup.extracting': 'estraggo…',
    'setup.ok': 'pronto',
    'setup.error': 'errore',
    'setup.retry': 'Riprova',

    'dl.cutHintMobile': 'Su Android il taglio è approssimato di qualche secondo (lo stream è diviso in pezzi). I video vengono salvati in .ts, si aprono con VLC.',
    'set.hintMobile': 'Su Android i video si guardano direttamente nell\'app e i download non usano programmi esterni. Con "Scegli" si apre il file manager del telefono: la prima volta l\'app chiede l\'accesso ai file.',
    'player.close': 'Chiudi',
    'player.error': 'Il player non riesce a riprodurre questo stream.',

    'dirs.needAccess': 'Per salvare nella cartella che scegli, attiva "Consenti l\'accesso per gestire tutti i file" e torna indietro.',
    'dirs.denied': 'Senza l\'accesso ai file posso salvare solo nella cartella Download.',
  },

  en: {
    'nav.live': 'Live TV',
    'nav.search': 'Search',
    'nav.downloads': 'Downloads',
    'nav.settings': 'Settings',

    'live.reload': 'Refresh',
    'live.loading': 'Loading channels…',
    'live.none': 'No channels found.',
    'live.opening': 'Opening {0}…',

    'search.ph': 'Search for a show, a series, a movie, a podcast…',
    'search.hint': 'Search runs on your computer: Rai never sees what you type. For podcasts, the covers of the results are loaded afterwards.',
    'search.tv': 'TV shows',
    'search.pod': 'Podcasts',
    'search.none': 'Nothing.',

    'prog.back': '← Back',
    'prog.loading': 'Loading…',
    'prog.noEpisodes': 'No episodes available.',
    'prog.empty': 'Empty.',
    'ep.season': 'S',
    'ep.episode': 'Ep',
    'ep.watch': 'Watch',
    'ep.listen': 'Listen',
    'ep.download': 'Download',
    'drm': 'Protected content (DRM), not supported.',

    'dl.loading': 'Loading…',
    'dl.error': 'Error',
    'dl.duration': 'Duration {0}',
    'dl.audioOnly': 'Audio only, saved as MP3.',
    'dl.quality': 'Quality',
    'dl.best': 'Best available',
    'dl.what': 'What to download',
    'dl.all': 'Everything',
    'dl.part': 'Just a part',
    'dl.from': 'From',
    'dl.to': 'To',
    'dl.endPh': 'end',
    'dl.cutHint': 'The cut is accurate to the second: ffmpeg re-encodes the part, so it takes longer.',
    'dl.subs': 'Subtitles',
    'dl.close': 'Close',
    'dl.go': 'Download',
    'dl.added': 'Added to downloads',

    'jobs.none': 'No downloads.',
    'jobs.cancel': 'Cancel',
    'status.queued': 'queued',
    'status.running': 'downloading',
    'status.processing': 'processing',
    'status.done': 'done',
    'status.error': 'error',
    'status.cancelled': 'cancelled',

    'set.dir': 'Download folder',
    'set.pick': 'Browse',
    'set.pickTitle': 'Download folder',
    'set.auto': 'empty = automatic',
    'set.proxy': 'Proxy',
    'set.proxyPh': 'http://host:port or socks5://host:port',
    'set.parallel': 'Parallel downloads',
    'set.subs': 'Download subtitles when available',
    'set.lang': 'Language',
    'set.theme': 'Theme',
    'set.dark': 'Dark',
    'set.light': 'Light',
    'set.save': 'Save',
    'set.saved': 'Saved',
    'set.check': 'Check components',
    'set.checking': 'Checking…',
    'set.reinstall': 'Re-download / update',
    'set.hint1': 'yt-dlp, ffmpeg and mpv are downloaded automatically on first launch from their official GitHub releases. If you leave the fields empty, the app uses those. "Re-download" is mostly for updating yt-dlp when Rai changes something.',
    'set.hint2': 'The number of parallel downloads applies on next launch. With a SOCKS proxy downloads work, playback doesn\'t (mpv doesn\'t support it).',

    'setup.checking': 'checking…',
    'setup.downloading': 'downloading',
    'setup.extracting': 'extracting…',
    'setup.ok': 'ready',
    'setup.error': 'error',
    'setup.retry': 'Retry',

    'dl.cutHintMobile': 'On Android the cut is accurate to a few seconds (the stream is split into chunks). Videos are saved as .ts and open in VLC.',
    'set.hintMobile': 'On Android videos play inside the app and downloads don\'t need external programs. "Choose" opens the phone\'s file manager: the first time the app asks for file access.',
    'player.close': 'Close',
    'player.error': 'The player can\'t play this stream.',

    'dirs.needAccess': 'To save in the folder you pick, turn on "Allow access to manage all files" and go back.',
    'dirs.denied': 'Without file access the app can only save in the Download folder.',
  },
};

let LANG = 'it';

function t(key, ...args) {
  const s = (STRINGS[LANG] && STRINGS[LANG][key]) ?? STRINGS.it[key] ?? key;
  return s.replace(/\{(\d)\}/g, (_, i) => args[i] ?? '');
}

function applyI18n(lang) {
  LANG = STRINGS[lang] ? lang : 'it';
  document.documentElement.lang = LANG;
  document.querySelectorAll('[data-i18n]').forEach((el) => (el.textContent = t(el.dataset.i18n)));
  document.querySelectorAll('[data-i18n-ph]').forEach((el) => (el.placeholder = t(el.dataset.i18nPh)));
}

function applyTheme(theme) {
  document.documentElement.dataset.theme = theme === 'light' ? 'light' : 'dark';
}

try {
  const cached = JSON.parse(localStorage.getItem('krp-ui') || '{}');
  applyTheme(cached.theme);
  if (cached.lang) LANG = cached.lang;
} catch {}

function rememberUi(lang, theme) {
  try { localStorage.setItem('krp-ui', JSON.stringify({ lang, theme })); } catch {}
}
