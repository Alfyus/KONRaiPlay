const { invoke, convertFileSrc } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const $ = (s, el = document) => el.querySelector(s);

function h(tag, props = {}, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === 'class') el.className = v;
    else if (k.startsWith('on')) el.addEventListener(k.slice(2), v);
    else if (v !== undefined && v !== null && v !== false) el.setAttribute(k, v === true ? '' : v);
  }
  for (const k of kids.flat()) {
    if (k === null || k === undefined || k === false) continue;
    el.append(k instanceof Node ? k : document.createTextNode(String(k)));
  }
  return el;
}

const thumb = (url) => (url ? `url("${convertFileSrc(url, 'thumb')}")` : '');
function img(cls, url) {
  const d = h('div', { class: cls });
  if (url) d.style.backgroundImage = thumb(url);
  return d;
}

let toastTimer;
function toast(msg, bad = false) {
  const t = $('#toast');
  t.textContent = msg;
  t.className = 'show' + (bad ? ' bad' : '');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (t.className = ''), bad ? 5000 : 2500);
}

let current = 'live';
function show(view) {
  document.querySelectorAll('.view').forEach((v) => v.classList.toggle('on', v.id === 'view-' + view));
  document.querySelectorAll('nav button').forEach((b) =>
    b.classList.toggle('on', b.dataset.view === view || (view === 'program' && b.dataset.view === 'search')));
  current = view;
  if (view === 'search') $('#q').focus();
}
document.querySelectorAll('nav button').forEach((b) => b.addEventListener('click', () => show(b.dataset.view)));
$('#back').addEventListener('click', () => show('search'));

async function loadLive() {
  const grid = $('#live-grid');
  grid.replaceChildren(h('p', { class: 'empty' }, t('live.loading')));
  try {
    const chans = await invoke('live_channels');
    grid.replaceChildren(
      ...chans.map((c) =>
        h('div', { class: 'card channel', onclick: () => play(c.relinker, c.name) },
          img('img', c.icon),
          h('div', { class: 'txt' }, h('div', { class: 't' }, c.name), h('div', { class: 's' }, c.now || ' ')))));
    if (!chans.length) grid.replaceChildren(h('p', { class: 'empty' }, t('live.none')));
  } catch (e) {
    grid.replaceChildren(h('p', { class: 'error' }, String(e)));
  }
}
$('#live-reload').addEventListener('click', loadLive);

let MOBILE = false;
invoke('platform').then((p) => {
  MOBILE = p === 'android';
  document.body.classList.toggle('mobile', MOBILE);
  if (MOBILE) sform.elements.download_dir.readOnly = true;
});

async function play(relinker, title) {
  toast(t('live.opening', title));
  try {
    await openPlayer(await invoke('stream_url', { relinker }), title);
  } catch (e) {
    toast(String(e), true);
  }
}

const video_el = $('#video');
let hls = null;
let hlsLoading = null;
let playSeq = 0;
let blobUrl = null;

function loadHls() {
  if (window.Hls) return Promise.resolve();
  hlsLoading ??= new Promise((ok, ko) => {
    const s = document.createElement('script');
    s.src = 'vendor/hls.min.js';
    s.onload = ok;
    s.onerror = () => ko(new Error('hls.js'));
    document.head.append(s);
  });
  return hlsLoading;
}

function proxyUrl(u) {
  const bytes = new TextEncoder().encode(u);
  let bin = '';
  for (const b of bytes) bin += String.fromCharCode(b);
  return convertFileSrc('', 'hlsproxy') + btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function playerStatus(msg) {
  const el = $('#player-status');
  el.textContent = msg || '';
  el.hidden = !msg;
}

const isDirectFile = (url) => /\.(mp3|m4a|aac|mp4)(\?|$)/i.test(url.split('#')[0]);

async function openPlayer(url, title) {
  $('#player-title').textContent = title;
  $('#player').hidden = false;
  stopPlayback();
  const seq = playSeq;

  playerStatus(t('prog.loading'));
  if (!isDirectFile(url)) {
    const proxied = proxyUrl(url);
    try {
      await loadHls();
    } catch {}
    if (seq !== playSeq) return;
    if (window.Hls && Hls.isSupported()) {
      let netRetries = 0;
      let mediaRetries = 0;
      let started = false;
      const fail = (msg) => {
        clearTimeout(watchdog);
        playerStatus(msg);
        toast(msg, true);
        if (hls) {
          hls.destroy();
          hls = null;
        }
      };
      const watchdog = setTimeout(() => !started && fail(t('player.error') + ' (timeout)'), 25000);
      hls = new Hls({ enableWorker: false, backBufferLength: 30 });
      hls.on(Hls.Events.MANIFEST_PARSED, () => video_el.play().catch(() => {}));
      hls.on(Hls.Events.FRAG_BUFFERED, () => {
        started = true;
        clearTimeout(watchdog);
        netRetries = 0;
        playerStatus('');
      });
      hls.on(Hls.Events.ERROR, (_, d) => {
        if (!d.fatal) return;
        const code = d.response && d.response.code ? ' HTTP ' + d.response.code : '';
        if (/^manifest/i.test(d.details)) return fail(t('player.error') + ' (' + d.details + code + ')');
        if (d.type === Hls.ErrorTypes.NETWORK_ERROR && netRetries < 3) {
          netRetries++;
          setTimeout(() => hls && hls.startLoad(), 1000 * netRetries);
          return;
        }
        if (d.type === Hls.ErrorTypes.MEDIA_ERROR && mediaRetries < 2) {
          mediaRetries++;
          hls.recoverMediaError();
          return;
        }
        fail(t('player.error') + ' (' + d.details + code + ')');
      });
      hls.loadSource(proxied);
      hls.attachMedia(video_el);
      return;
    }
    url = proxied;
  } else if (settings?.proxy) {
    // i file diretti (podcast) con un proxy impostato passano tutti da Rust
    try {
      const res = await fetch(proxyUrl(url));
      if (!res.ok) throw new Error('HTTP ' + res.status);
      const blob = await res.blob();
      if (seq !== playSeq) return;
      url = blobUrl = URL.createObjectURL(blob);
    } catch {
      if (seq === playSeq) playerStatus(t('player.error'));
      return;
    }
  }
  video_el.src = url;
  video_el.play().catch(() => {});
}

function stopPlayback() {
  playSeq++;
  if (hls) {
    hls.destroy();
    hls = null;
  }
  video_el.pause();
  video_el.removeAttribute('src');
  video_el.load();
  if (blobUrl) {
    URL.revokeObjectURL(blobUrl);
    blobUrl = null;
  }
}

function closePlayer() {
  stopPlayback();
  playerStatus('');
  $('#player').hidden = true;
}
$('#player-close').addEventListener('click', closePlayer);
video_el.addEventListener('error', () => {
  if (!$('#player').hidden && !hls && video_el.getAttribute('src')) {
    playerStatus(t('player.error'));
    toast(t('player.error'), true);
  }
});
video_el.addEventListener('playing', () => playerStatus(''));

let searchTimer;
$('#q').addEventListener('input', (ev) => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(() => search(ev.target.value), 180);
});

let searchSeq = 0;
async function search(q) {
  const tv = $('#results');
  const pod = $('#pod-results');
  const seq = ++searchSeq;
  if (!q.trim()) {
    tv.replaceChildren();
    pod.replaceChildren();
    $('#tv-head').hidden = $('#pod-head').hidden = true;
    return;
  }
  $('#tv-head').hidden = $('#pod-head').hidden = false;

  invoke('search_programs', { query: q })
    .then((res) => {
      if (seq !== searchSeq) return;
      tv.replaceChildren(...(res.length ? res.map((p) => programCard(p, 'tv')) : [h('p', { class: 'empty' }, t('search.none'))]));
    })
    .catch((e) => seq === searchSeq && tv.replaceChildren(h('p', { class: 'error' }, String(e))));

  await new Promise((r) => setTimeout(r, 350));
  if (seq !== searchSeq) return;
  try {
    const res = await invoke('search_podcasts', { query: q });
    if (seq !== searchSeq) return;
    if (!res.length) return pod.replaceChildren(h('p', { class: 'empty' }, t('search.none')));
    pod.replaceChildren(...res.map((p) => programCard(p, 'pod')));
  } catch (e) {
    if (seq === searchSeq) pod.replaceChildren(h('p', { class: 'error' }, String(e)));
  }
}

function programCard(p, kind) {
  const title = h('div', { class: 't', title: p.name }, p.name);
  const pic = img('img', p.image);
  const card = h('div', { class: 'card' + (kind === 'pod' ? ' pod' : ''), onclick: () => openProgram(p.path, kind) },
    pic, h('div', { class: 'txt' }, title));
  if (kind === 'pod') {
    invoke('podcast_card', { path: p.path })
      .then((c) => {
        if (c.name) { title.textContent = c.name; title.title = c.name; }
        if (c.image) pic.style.backgroundImage = thumb(c.image);
      })
      .catch(() => {});
  }
  return card;
}

async function openProgram(path, kind = 'tv') {
  show('program');
  const box = $('#program');
  box.replaceChildren(h('p', { class: 'empty' }, t('prog.loading')));
  let prog;
  try {
    prog = await invoke(kind === 'pod' ? 'get_podcast' : 'get_program', { path });
  } catch (e) {
    return box.replaceChildren(h('p', { class: 'error' }, String(e)));
  }

  const list = h('div', { id: 'eps' });
  const sets = h('div', { class: 'sets' });
  box.replaceChildren(
    h('div', { class: 'prog-head' },
      img('img', prog.image),
      h('div', {},
        h('h2', {}, prog.name),
        prog.year ? h('div', { class: 'hint' }, prog.year) : null,
        h('p', {}, prog.description))),
    sets,
    list);

  if (prog.film_path) {
    list.replaceChildren(episodeRow({ title: prog.name, subtitle: '', description: '', path: prog.film_path, image: prog.image, duration: '' }, kind));
    return;
  }
  if (!prog.sets.length) {
    list.replaceChildren(h('p', { class: 'empty' }, t('prog.noEpisodes')));
    return;
  }

  const select = async (i) => {
    sets.querySelectorAll('button').forEach((b, j) => b.classList.toggle('on', i === j));
    list.replaceChildren(h('p', { class: 'empty' }, t('prog.loading')));
    try {
      const eps = await invoke(kind === 'pod' ? 'get_podcast_episodes' : 'get_episodes', { path: prog.sets[i].path });
      list.replaceChildren(...(eps.length ? eps.map((ep) => episodeRow(ep, kind)) : [h('p', { class: 'empty' }, t('prog.empty'))]));
    } catch (e) {
      list.replaceChildren(h('p', { class: 'error' }, String(e)));
    }
  };
  sets.replaceChildren(...prog.sets.map((s, i) => h('button', { onclick: () => select(i) }, s.label)));
  select(0);
}

function episodeRow(ep, kind = 'tv') {
  const num = [ep.season && t('ep.season') + ' ' + ep.season, ep.episode && t('ep.episode') + ' ' + ep.episode].filter(Boolean).join(' · ');
  const sub = [num, ep.duration, ep.subtitle !== ep.title ? ep.subtitle : ''].filter(Boolean).join(' — ');
  return h('div', { class: 'ep' },
    img('img', ep.image),
    h('div', { class: 'info' },
      h('div', { class: 't' }, ep.title),
      h('div', { class: 's' }, sub || ep.description)),
    h('div', { class: 'acts' },
      h('button', { class: 'ghost', onclick: () => watch(ep.path, kind) }, t(kind === 'pod' ? 'ep.listen' : 'ep.watch')),
      h('button', { onclick: () => openDownload(ep.path, kind) }, t('ep.download'))));
}

const infoCmd = (kind) => (kind === 'pod' ? 'get_audio' : 'get_video');

async function watch(path, kind = 'tv') {
  try {
    const v = await invoke(infoCmd(kind), { path });
    if (v.drm) return toast(t('drm'), true);
    play(v.relinker, v.title);
  } catch (e) {
    toast(String(e), true);
  }
}

const dlg = $('#dl-dialog');
const form = $('#dl-form');
let video = null;
$('#dl-close').addEventListener('click', () => dlg.close());

const pad = (n) => String(n).padStart(2, '0');
const hms = (s) => `${pad(Math.floor(s / 3600))}:${pad(Math.floor(s / 60) % 60)}:${pad(s % 60)}`;
const secs = (txt) => {
  const p = txt.trim().split(':').map(Number);
  if (!txt.trim() || p.some(isNaN)) return null;
  return p.reduce((a, x) => a * 60 + x, 0);
};

async function openDownload(path, kind = 'tv') {
  video = null;
  $('#dl-title').textContent = t('dl.loading');
  $('#dl-meta').textContent = '';
  $('#dl-error').textContent = '';
  $('#dl-body').hidden = false;
  $('#dl-go').disabled = true;
  form.reset();
  $('#range').classList.add('off');
  form.subtitles.checked = settings?.subtitles ?? true;
  dlg.showModal();

  try {
    video = await invoke(infoCmd(kind), { path });
  } catch (e) {
    $('#dl-title').textContent = t('dl.error');
    $('#dl-error').textContent = String(e);
    return;
  }
  $('#dl-title').textContent = video.title;
  $('#dl-meta').textContent = video.duration ? t('dl.duration', video.duration) : '';

  if (video.drm) {
    $('#dl-body').hidden = true;
    $('#dl-error').textContent = t('drm');
    return;
  }
  $('#dl-audio').hidden = !video.audio;
  $('#dl-quality').hidden = video.audio;
  $('#dl-subs').hidden = video.audio || MOBILE;
  form.subtitles.disabled = !video.has_subtitles;
  if (!video.has_subtitles) form.subtitles.checked = false;

  const d = video.duration_secs || 0;
  for (const r of [$('#r-start'), $('#r-end')]) r.max = d;
  $('#r-start').value = 0;
  $('#r-end').value = d;
  $('#r-start').disabled = $('#r-end').disabled = !d;
  $('#dl-go').disabled = false;
}

form.addEventListener('change', (e) => {
  if (e.target.name === 'mode') $('#range').classList.toggle('off', e.target.value !== 'range');
});

$('#r-start').addEventListener('input', (e) => {
  const v = +e.target.value;
  if (v >= +$('#r-end').value) e.target.value = Math.max(0, +$('#r-end').value - 1);
  form.start.value = hms(+e.target.value);
});
$('#r-end').addEventListener('input', (e) => {
  const v = +e.target.value;
  if (v <= +$('#r-start').value) e.target.value = +$('#r-start').value + 1;
  form.end.value = +e.target.value >= +e.target.max ? '' : hms(+e.target.value);
});
form.start.addEventListener('change', () => { const s = secs(form.start.value); if (s !== null) $('#r-start').value = s; });
form.end.addEventListener('change', () => { const s = secs(form.end.value); if (s !== null) $('#r-end').value = s; });

form.addEventListener('submit', async (e) => {
  e.preventDefault();
  if (!video) return;
  const range = form.mode.value === 'range';
  const req = {
    page_url: video.page_url,
    title: video.title,
    quality: form.quality.value,
    start: range ? form.start.value : '',
    end: range ? form.end.value : '',
    duration_secs: video.duration_secs || 0,
    subtitles: form.subtitles.checked && !form.subtitles.disabled,
    audio: !!video.audio,
  };
  $('#dl-go').disabled = true;
  try {
    await invoke('start_download', { req, relinker: video.relinker });
    dlg.close();
    toast(t('dl.added'));
  } catch (err) {
    $('#dl-error').textContent = String(err);
    $('#dl-go').disabled = false;
  }
});

const jobs = new Map();

function renderJob(ev) {
  let j = jobs.get(ev.id);
  if (!j) {
    const bar = h('i');
    j = {
      el: h('div', { class: 'job' }),
      bar,
      prog: h('div', { class: 'prog' }, bar),
      st: h('span', { class: 'st' }),
      msg: h('div', { class: 'msg' }),
      btn: h('button', { class: 'ghost', onclick: () => invoke('cancel_download', { id: ev.id }) }, t('jobs.cancel')),
    };
    j.el.append(h('div', { class: 'top' }, h('span', { class: 't' }, ev.title), j.st, j.btn), j.prog, j.msg);
    jobs.set(ev.id, j);
    const box = $('#jobs');
    box.querySelector('.empty')?.remove();
    box.prepend(j.el);
  }

  const finished = ['done', 'error', 'cancelled'].includes(ev.status);
  j.el.className = 'job ' + ev.status;
  const extra = [ev.percent != null ? ev.percent.toFixed(1) + '%' : '', ev.speed, ev.eta && 'ETA ' + ev.eta]
    .filter((x) => x && !x.includes('NA')).join(' · ');
  j.st.textContent = t('status.' + ev.status) + (extra && !finished ? ' — ' + extra : '');
  j.prog.classList.toggle('busy', ev.percent == null && !finished);
  if (ev.percent != null) j.bar.style.width = ev.percent + '%';
  if (ev.message) j.msg.textContent = ev.message;
  j.btn.hidden = finished;

  const active = [...jobs.values()].filter((x) => !/done|error|cancelled/.test(x.el.className)).length;
  $('#dl-count').textContent = active ? active : '';
}
listen('download', (e) => renderJob(e.payload));

let settings = null;
const sform = $('#settings');

async function loadSettings() {
  settings = await invoke('get_settings');
  for (const [k, v] of Object.entries(settings)) {
    const f = sform.elements[k];
    if (!f) continue;
    if (f.type === 'checkbox') f.checked = v;
    else f.value = v;
  }
  applyUi(settings.language, settings.theme);
}

function applyUi(lang, theme) {
  const changed = lang !== LANG;
  applyI18n(lang);
  applyTheme(theme);
  rememberUi(lang, theme);
  if (changed) {
    loadLive();
    renderSetup();
    if ($('#q').value.trim()) search($('#q').value);
  }
}

sform.addEventListener('submit', async (e) => {
  e.preventDefault();
  const n = {};
  for (const k of Object.keys(settings)) {
    const f = sform.elements[k];
    if (!f) continue;
    n[k] = f.type === 'checkbox' ? f.checked : f.type === 'number' ? Math.max(1, +f.value || 1) : f.value.trim();
  }
  try {
    await invoke('save_settings', { new: n });
    settings = n;
    applyUi(n.language, n.theme);
    toast(t('set.saved'));
  } catch (err) {
    toast(String(err), true);
  }
});

for (const name of ['language', 'theme']) sform.elements[name].addEventListener('change', () => sform.requestSubmit());

$('#pick-dir').addEventListener('click', async () => {
  if (MOBILE) return pickAndroidDir();
  const dir = await invoke('plugin:dialog|open', { options: { directory: true, title: t('set.pickTitle') } });
  if (dir) sform.elements.download_dir.value = dir;
});

async function pickAndroidDir() {
  try {
    let { granted } = await invoke('android_storage', { action: 'has' });
    if (!granted) {
      toast(t('dirs.needAccess'));
      ({ granted } = await invoke('android_storage', { action: 'request' }));
      if (!granted) return toast(t('dirs.denied'), true);
    }
    const { path } = await invoke('android_storage', { action: 'pick' });
    if (!path) return;
    await invoke('check_writable', { path });
    sform.elements.download_dir.value = path;
    sform.requestSubmit();
  } catch (e) {
    toast(String(e), true);
  }
}

$('#check-tools').addEventListener('click', async () => {
  $('#tools').textContent = t('set.checking');
  const r = await invoke('check_tools');
  $('#tools').textContent = Object.entries(r).map(([k, v]) => `${k.padEnd(7)} ${v}`).join('\n');
});

const setup = new Map();
let setupHideTimer;

function renderSetup() {
  const box = $('#setup');
  const items = ['yt-dlp', 'ffmpeg'].map((k) => setup.get(k)).filter(Boolean);
  if (!items.length) return;
  const rows = [
    ...items.map((ev) => {
      const busy = ev.state === 'downloading' || ev.state === 'extracting' || ev.state === 'checking';
      const bar = h('i');
      const prog = h('div', { class: 'prog' + (ev.percent == null && busy ? ' busy' : '') }, bar);
      if (ev.percent != null) bar.style.width = ev.percent + '%';
      const cls = ev.state === 'ok' ? 'good' : ev.state === 'error' ? 'bad' : '';
      let text = t('setup.' + ev.state);
      if (ev.state === 'downloading' && ev.percent != null) text += ' ' + Math.round(ev.percent) + '%';
      if (ev.message && ev.state !== 'checking' && ev.state !== 'extracting') text += ' — ' + ev.message;
      return h('div', { class: 'row' }, h('span', { class: 'name' }, ev.tool), h('span', { class: 'state ' + cls }, text), busy ? prog : null);
    }),
    items.some((x) => x.state === 'error')
      ? h('div', { class: 'row' }, h('button', { class: 'ghost', onclick: () => invoke('reinstall_tools', { force: false }) }, t('setup.retry')))
      : null,
  ];
  box.replaceChildren(...rows.filter(Boolean));

  const allOk = items.length === 2 && items.every((x) => x.state === 'ok');
  const working = items.some((x) => ['checking', 'downloading', 'extracting'].includes(x.state));
  const firstRun = items.some((x) => x.state === 'downloading' || x.state === 'extracting');
  clearTimeout(setupHideTimer);
  if (allOk) {
    if (box.hidden && !box.dataset.shown) return;
    setupHideTimer = setTimeout(() => (box.hidden = true), 2500);
  } else if (working && !firstRun && box.hidden) {
    return;
  }
  box.hidden = false;
  box.dataset.shown = '1';
}

listen('setup', (e) => {
  setup.set(e.payload.tool, e.payload);
  renderSetup();
});
invoke('setup_state').then((list) => {
  for (const ev of list) if (!setup.has(ev.tool)) setup.set(ev.tool, ev);
  renderSetup();
});

$('#reinstall-tools').addEventListener('click', () => {
  $('#setup').dataset.shown = '1';
  $('#setup').hidden = false;
  invoke('reinstall_tools', { force: true });
});

applyI18n(LANG);

loadSettings();
loadLive();
