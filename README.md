<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" alt="">
</p>

<h1 align="center">KONRaiPlay</h1>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/Alfyus/KONRaiPlay?style=flat-square&color=ffe45c&labelColor=1f242b" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android-1f242b?style=flat-square" alt="Windows, macOS, Linux, Android">
  <img src="https://img.shields.io/badge/size-~6%20MB-1f242b?style=flat-square" alt="About 6 MB">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-1f242b?style=flat-square" alt="GPL-3.0"></a>
</p>

<p align="center">
  🇮🇹 Italiano · <a href="README.en.md">🇬🇧 Read in English</a> · <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <img src="docs/Screenshot.png" width="780" alt="KONdata cleaner showing the GPS position, phone model and author name found inside a photo">
</p>

Un client per RaiPlay e RaiPlay Sound (Windows, macOS, Linux e Android): guardi le dirette, cerchi programmi e podcast, scarichi gli episodi (anche solo un pezzo, tagliato al secondo).
Niente account, niente pubblicità, niente roba che gira in background.

**No tracker, no cookies.**

Scritto in Rust con Tauri, quindi è leggero: niente Electron, niente Chromium impacchettato dentro.

## Fuori dall'Italia

Purtroppo molti canali e contenuti di RaiPlay sono disponibili solo in Italia, per via dei diritti di trasmissione. Dall'estero quasi tutte le dirette e buona parte del catalogo risultano bloccate: non è un errore dell'app.

Se non ti trovi in Italia puoi usare una VPN con un server italiano. Per rapporto qualità/prezzo ti consiglio [Mullvad VPN](https://mullvad.net/en) o [Proton VPN](https://protonvpn.com/): serve il piano a pagamento, perché quello gratuito non include l'Italia. Tieni presente che Rai a volte blocca anche le VPN.



## Cosa fa

- Dirette di tutti i canali Rai, con cosa va in onda in quel momento
- Ricerca nel catalogo (programmi, serie, film) con stagioni ed episodi
- Podcast di RaiPlay Sound nella stessa ricerca: si ascoltano con mpv e si scaricano in MP3
- Download con scelta della qualità e dei sottotitoli
- Download di un intervallo preciso (es. dal minuto 12:30 al 25:00) invece del video intero
- Coda di download con avanzamento, velocità e possibilità di annullare
- Interfaccia in italiano o inglese, tema scuro o chiaro (dalle impostazioni)

## Cosa NON fa

I contenuti protetti da DRM (molti film, alcune fiction, eventi sportivi) **non sono supportati** e non lo saranno.
L'app se ne accorge prima di partire e te lo dice. Aggirare il DRM è illegale e non è quello che mi interessa fare.

Funziona solo con quello che Rai rende già visibile gratis e senza cifratura, cioè la maggior parte del catalogo. Su RaiPlay Sound alcune puntate integrali richiedono l'account Rai: quelle non si possono scaricare, perché l'app non fa login.

## Privacy, detta onestamente

"No tracker, no cookies" significa questo:

- l'app non carica nessuno degli script di analytics e misurazione che trovi sul sito di RaiPlay
- nessun cookie, né nel client HTTP né in yt-dlp (`--no-cookies`), niente login
- stesso User-Agent generico per tutti, niente ID dispositivo
- anche le miniature passano dal backend, non dalla WebView
- la **ricerca è locale**: l'app scarica una volta l'elenco dei programmi (e quello dei podcast) e filtra sul tuo PC, quindi Rai non sa cosa stai cercando. Per i podcast l'elenco contiene solo gli identificativi, quindi titolo e copertina dei risultati vengono chiesti a Rai dopo: Rai vede quali podcast ti sono comparsi, non cosa hai scritto
- nessuna telemetria
- gli unici server che l'app contatta oltre a Rai sono le release di GitHub, e solo per scaricare o aggiornare yt-dlp, ffmpeg e mpv (vedi sotto)

Quello che **non** si può evitare: per ricevere un video devi collegarti ai server Rai, quindi Rai vede il tuo IP e cosa guardi. Se ti dà fastidio puoi impostare un proxy/VPN nelle impostazioni (deve uscire in Italia, altrimenti molti contenuti sono bloccati).

Nota: mpv non supporta i proxy SOCKS. Se ne imposti uno, i download passano dal proxy ma la riproduzione viene bloccata invece di partire senza proxy alle tue spalle.

## Scaricare

Gli eseguibili sono nella pagina [Releases](https://github.com/Alfyus/KONRaiPlay/releases):

- **Windows**: `KONRaiPlay_x.y.z_x64-setup.exe` (oppure il `.msi`)
- **macOS**: `.dmg` per Apple Silicon (`aarch64`) o Intel (`x64`)
- **Linux**: `.AppImage` (va ovunque), `.deb` o `.rpm`
- **Android**: `KONRaiPlay_x.y.z_android.apk`

L'app non è firmata, quindi:

- su Windows SmartScreen può lamentarsi: "Ulteriori informazioni" > "Esegui comunque"
- su Android va permessa l'installazione da "origini sconosciute" per l'app con cui apri l'APK (browser o file manager)
- su macOS, al primo avvio dice che non può verificare lo sviluppatore: apri Impostazioni di Sistema > Privacy e sicurezza e clicca "Apri comunque". Se invece dice che l'app è danneggiata, è la quarantena di Gatekeeper:
  `xattr -cr /Applications/KONRaiPlay.app`

Le release vengono compilate da GitHub Actions (`.github/workflows/release.yml`): si lancia da Actions > release > Run workflow e crea una bozza di release con la versione scritta in `tauri.conf.json`.

## Android

Su Android yt-dlp, ffmpeg e mpv non ci sono, quindi l'app fa da sé:

- i video e le dirette si guardano dentro l'app, con [hls.js](https://github.com/video-dev/hls.js) (lo stream passa dal backend, quindi stesso User-Agent e stesso proxy)
- i download li fa un downloader HLS interno (`hls.rs`, `native.rs`), con supporto alla cifratura AES-128 che Rai usa su parte del catalogo
- i video vengono salvati in `.ts` (si aprono con VLC), i podcast in MP3 quando Rai li fornisce in MP3, cioè quasi sempre
- il taglio per minutaggio è approssimato di qualche secondo, perché lo stream è diviso in pezzi e senza ffmpeg non si può tagliare dentro un pezzo
- i file vanno di base in `Download`; dalle impostazioni, con "Scegli", si apre il file manager del telefono e puoi prendere qualsiasi cartella. Per scriverci l'app chiede il permesso "Accesso a tutti i file" (serve solo per questo: senza, i download restano in `Download`)

## Requisiti

Il lavoro pesante lo fanno tre programmi esterni: [yt-dlp](https://github.com/yt-dlp/yt-dlp) per i download, [ffmpeg](https://ffmpeg.org/) per unire audio e video e per il taglio preciso, [mpv](https://mpv.io/) per guardare.

**Non devi installarli tu.** Al primo avvio l'app controlla se ci sono e scarica quelli che mancano nella sua cartella dati, dalle release ufficiali:

| | Windows | macOS | Linux |
|---|---|---|---|
| yt-dlp | [yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp) | idem | idem |
| ffmpeg | [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) | [eugeneware/ffmpeg-static](https://github.com/eugeneware/ffmpeg-static) | BtbN/FFmpeg-Builds |
| mpv | [mpv-player/mpv](https://github.com/mpv-player/mpv/releases) | mpv-player/mpv | gestore pacchetti |

Dove la fonte pubblica i checksum (yt-dlp, ffmpeg di BtbN, mpv) il file viene verificato con SHA-256 prima di usarlo, altrimenti viene scartato. Il download passa dal proxy, se ne hai impostato uno.

Su Linux mpv non ha una build portabile ufficiale, quindi va installato dalla distro (`sudo apt install mpv`, `sudo dnf install mpv`, ecc.). Il pacchetto `.deb`/`.rpm` lo tira giù da solo come dipendenza, l'AppImage no.

Se preferisci usare versioni tue (es. installate con Scoop o Homebrew) basta che siano nel PATH, oppure indichi il percorso nelle impostazioni: in quel caso l'app non scarica niente.

yt-dlp va aggiornato spesso, perché è la prima cosa che si rompe quando Rai cambia qualcosa. In Impostazioni c'è "Riscarica / aggiorna".

## Compilare

Serve Rust (1.80 o più recente) e la CLI di Tauri:

```
cargo install tauri-cli --version "^2"
```

Poi dalla cartella del progetto:

```
cargo tauri dev      # avvia in modalità sviluppo
cargo tauri build    # crea l'installer in src-tauri/target/release/bundle
```

Su Linux servono anche le librerie di WebKitGTK, vedi i [prerequisiti di Tauri](https://v2.tauri.app/start/prerequisites/).

## Struttura

```
src/              interfaccia (index.html, style.css, main.js, i18n.js per le traduzioni)
src-tauri/src/
  rai.rs          lettura del catalogo dai JSON di RaiPlay
  sound.rs        podcast di RaiPlay Sound
  relinker.rs     risoluzione degli stream, rilevamento DRM e blocco geografico
  download.rs     coda di download e gestione di yt-dlp
  tools.rs        installazione automatica di yt-dlp, ffmpeg e mpv
  hls.rs          lettura delle playlist HLS e decifratura (Android)
  native.rs       download senza yt-dlp/ffmpeg (Android)
  proxy.rs        proxy HLS per il player interno (Android)
  android_fs.rs   permesso file e scelta cartella (Android)
  player.rs       avvio di mpv
  net.rs          client HTTP (niente cookie, UA fisso, proxy)
  settings.rs     impostazioni salvate in locale
src-tauri/android/  MainActivity (barre di sistema) e KonFsPlugin (file manager), copiati nel progetto Android dalla build
```

## Quando smette di funzionare

Rai non ha un'API pubblica: l'app usa gli stessi JSON che usa il sito, e ogni tanto Rai li cambia senza avvisare.
Se il catalogo o le dirette smettono di caricarsi, il problema è quasi sicuramente in `rai.rs`, `sound.rs` o `relinker.rs`. Se invece i download falliscono, prova prima ad aggiornare yt-dlp (Impostazioni > "Riscarica / aggiorna").

Le segnalazioni sono benvenute, meglio ancora se con il link della pagina RaiPlay che non va.

## Da fare

- mpv dentro la finestra dell'app invece che in una finestra separata
- radio in diretta (Radio 1, 2, 3...)
- guida TV dei canali

## Licenza

GPL-3.0-or-later. Vedi [LICENSE](LICENSE).

Incluso nel progetto: [hls.js](https://github.com/video-dev/hls.js) (Apache-2.0, `src/vendor/`).

KONRaiPlay non è affiliato in nessun modo a Rai - Radiotelevisione Italiana. RaiPlay è un marchio di Rai. Usalo per uso personale e nel rispetto delle condizioni del servizio.
