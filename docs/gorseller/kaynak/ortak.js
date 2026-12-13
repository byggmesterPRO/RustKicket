// RustKicket tanıtım görselleri: ortak betik (tema seçimi, simgeler, uygulama penceresi maketi).

// ?tema=acik → açık sayfa teması
const PARAM = new URLSearchParams(location.search);
const ACIK = PARAM.get('tema') === 'acik';
if (ACIK) document.body.classList.add('acik');

// Tek çizgili simgeler (24×24)
const KALKAN = '<path d="M12 2.8l8 3v6.1c0 4.9-3.3 8.4-8 9.9-4.7-1.5-8-5-8-9.9V5.8z"/>';
const YOLLAR = {
  izgara: '<rect x="3" y="3" width="7" height="7" rx="1.6"/><rect x="14" y="3" width="7" height="7" rx="1.6"/><rect x="3" y="14" width="7" height="7" rx="1.6"/><rect x="14" y="14" width="7" height="7" rx="1.6"/>',
  oynat: '<rect x="2" y="4" width="20" height="14" rx="2.5"/><path d="M10 8.3v5.4l4.6-2.7z" fill="currentColor"/><path d="M8 21h8"/>',
  oynatDolu: '<path d="M7 4.5v15l12.5-7.5z" fill="currentColor"/>',
  duraklat: '<path d="M8 5v14M16 5v14" stroke-width="3"/>',
  sohbet: '<path d="M21 11.5a8.5 8.5 0 0 1-12.3 7.6L3.5 20.5l1.4-4.8A8.5 8.5 0 1 1 21 11.5z"/>',
  yildiz: '<path d="M12 3.2l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17.2l-5.4 2.9 1-6.1-4.4-4.3 6.1-.9z"/>',
  gonder: '<path d="M21 3L10 14"/><path d="M21 3l-7 18-4-7-7-4z"/>',
  kalp: '<path d="M12 20s-7.5-4.6-9.2-9.4C1.7 7.2 4 4 7.3 4c2 0 3.4 1.1 4.7 2.8C13.3 5.1 14.7 4 16.7 4 20 4 22.3 7.2 21.2 10.6 19.5 15.4 12 20 12 20z"/>',
  kontrast: '<circle cx="12" cy="12" r="9"/><path d="M12 3a9 9 0 0 1 0 18z" fill="currentColor"/>',
  dunya: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3c2.5 2.6 3.8 5.6 3.8 9s-1.3 6.4-3.8 9c-2.5-2.6-3.8-5.6-3.8-9S9.5 5.6 12 3z"/>',
  kalkan: KALKAN,
  kalkanTik: KALKAN + '<path d="M8.6 12.1l2.4 2.4 4.5-4.7"/>',
  kilit: '<rect x="4" y="10.5" width="16" height="10.5" rx="2.5"/><path d="M8 10.5V7.5a4 4 0 0 1 8 0v3"/><path d="M12 14.5v2.5"/>',
  kilitAcik: '<rect x="4" y="10.5" width="16" height="10.5" rx="2.5"/><path d="M8 10.5V7.5a4 4 0 0 1 7.7-1.5"/>',
  anahtar: '<circle cx="7.5" cy="15.5" r="4.5"/><path d="M10.7 12.3L20 3"/><path d="M16.5 6.5l2.5 2.5"/><path d="M14 9l2 2"/>',
  gozKapali: '<path d="M3 3l18 18"/><path d="M10.6 5.1A9.9 9.9 0 0 1 12 5c5.5 0 9 5 10 7-.5 1-1.5 2.6-3 4"/><path d="M6.6 6.6C4.4 8 2.8 10.2 2 12c1 2 4.5 7 10 7 1.7 0 3.2-.5 4.5-1.2"/><path d="M9.9 9.9a3 3 0 0 0 4.2 4.2"/>',
  goz: '<path d="M2 12c1-2 4.5-7 10-7s9 5 10 7c-1 2-4.5 7-10 7S3 14 2 12z"/><circle cx="12" cy="12" r="3"/>',
  kod: '<path d="M8 7l-5 5 5 5"/><path d="M16 7l5 5-5 5"/><path d="M13.5 4l-3 16"/>',
  tik: '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
  carpi: '<path d="M6.5 6.5l11 11"/><path d="M17.5 6.5l-11 11"/>',
  eksi: '<path d="M6 12h12"/>',
  kare: '<rect x="6" y="6" width="12" height="12" rx="1"/>',
  sunucu: '<rect x="3" y="4" width="18" height="7" rx="2"/><rect x="3" y="13" width="18" height="7" rx="2"/><path d="M7 7.5h.01M7 16.5h.01"/>',
  kullanici: '<circle cx="12" cy="8" r="4"/><path d="M4 21c.8-4 4-6.5 8-6.5s7.2 2.5 8 6.5"/>',
  kullaniciYok: '<circle cx="12" cy="8" r="4"/><path d="M4 21c.8-4 4-6.5 8-6.5 1.3 0 2.5.3 3.6.8"/><path d="M17 17l4 4M21 17l-4 4"/>',
  pencere: '<rect x="2.5" y="4" width="19" height="16" rx="2.5"/><path d="M2.5 8.5h19"/><path d="M6 6.3h.01M8.5 6.3h.01"/>',
  arama: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/>',
  ses: '<path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4 4 0 0 1 0 6"/><path d="M18.5 6.5a7.5 7.5 0 0 1 0 11"/>',
  tamEkran: '<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>',
  tiyatro: '<rect x="2.5" y="6" width="19" height="12" rx="2"/><path d="M15 6v12"/>',
  cop: '<path d="M4 7h16"/><path d="M9 7V4.5h6V7"/><path d="M6.5 7l1 13h9l1-13"/>',
  tip: '<path d="M3.5 20L9 5h1.5L16 20"/><path d="M5.6 14.5h8.3"/><path d="M17.5 10h4M19.5 8v4"/>',
  ok: '<path d="M5 12h14"/><path d="M13 6l6 6-6 6"/>',
  grafik: '<path d="M4 20V11M10 20V5M16 20v-6M2 20h20"/>',
  reklam: '<rect x="2.5" y="5" width="19" height="14" rx="2.5"/><path d="M6.3 15.5l2.6-7h.6l2.6 7M7.2 13.3h3.6"/><path d="M14.3 8.5v7h1.5a3.5 3.5 0 0 0 0-7z"/>',
  bocek: '<rect x="7" y="7.5" width="10" height="13" rx="5"/><path d="M12 11.5v9"/><path d="M3 13.5h4M17 13.5h4M4 8l3 2M20 8l-3 2M4 20l3-2M20 20l-3-2"/><path d="M9 7.5a3 3 0 0 1 6 0"/>',
  hedef: '<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3"/>',
  terminal: '<rect x="2.5" y="4" width="19" height="16" rx="2.5"/><path d="M7 10l3 2.5L7 15"/><path d="M12.5 15h4.5"/>',
  simsek: '<path d="M13 2.5L4.5 14H11l-1 7.5L18.5 10H12z"/>',
  kulaklik: '<path d="M4 15v-3a8 8 0 0 1 16 0v3"/><rect x="3" y="14" width="4.5" height="7" rx="1.5"/><rect x="16.5" y="14" width="4.5" height="7" rx="1.5"/>',
  paket: '<path d="M3 7.5L12 3l9 4.5v9L12 21l-9-4.5z"/><path d="M3 7.5l9 4.5 9-4.5M12 12v9"/>',
  belge: '<path d="M6 2.5h8l4 4v15H6z"/><path d="M14 2.5v4h4"/><path d="M9 12h6M9 16h6"/>',
  dal: '<circle cx="6" cy="5.5" r="2.5"/><circle cx="6" cy="18.5" r="2.5"/><circle cx="18" cy="8" r="2.5"/><path d="M6 8v8"/><path d="M18 10.5c0 4-5 3.5-10.5 6.5"/>',
  kurallar: '<path d="M5 4h14v16H5z"/><path d="M8.5 8.5h7M8.5 12h7M8.5 15.5h4"/>',
  ayar: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.6 1.6 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.6 1.6 0 0 0-1.8-.3 1.6 1.6 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.6 1.6 0 0 0-1-1.5 1.6 1.6 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.6 1.6 0 0 0 .3-1.8 1.6 1.6 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.6 1.6 0 0 0 1.5-1 1.6 1.6 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.6 1.6 0 0 0 1.8.3H9a1.6 1.6 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.6 1.6 0 0 0 1 1.5 1.6 1.6 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.6 1.6 0 0 0-.3 1.8V9a1.6 1.6 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.6 1.6 0 0 0-1.5 1z"/>',
  bulut: '<path d="M7 18.5h10.5a4 4 0 0 0 .6-8 6 6 0 0 0-11.6 1.5A3.3 3.3 0 0 0 7 18.5z"/>',
};
function ikon(ad, ek = '') {
  return `<svg class="i ${ek}" viewBox="0 0 24 24" aria-hidden="true">${YOLLAR[ad]}</svg>`;
}
// data-ikon="ad" taşıyan öğelere simgeyi yerleştir
function simgeleriYerlestir(kok = document) {
  kok.querySelectorAll('[data-ikon]').forEach(el => { el.insertAdjacentHTML('afterbegin', ikon(el.dataset.ikon)); el.removeAttribute('data-ikon'); });
}

// Yayın sahnesi için soyut, telifsiz "synthwave" çizimi
function sahneSanati(kimlik = 's') {
  const yatay = Array.from({ length: 9 }, (_, i) => {
    const y = 600 + Math.pow(i / 8, 1.8) * 300;
    return `<line x1="0" y1="${y.toFixed(1)}" x2="1600" y2="${y.toFixed(1)}"/>`;
  }).join('');
  const dikey = Array.from({ length: 23 }, (_, i) => {
    const x = -1400 + i * 200;
    return `<line x1="800" y1="600" x2="${x}" y2="900"/>`;
  }).join('');
  const seritler = [0, 1, 2, 3, 4, 5].map(i => `<rect x="500" y="${420 + i * 30}" width="600" height="${4 + i * 2.2}" fill="#140B2E"/>`).join('');
  const yildizlar = Array.from({ length: 60 }, (_, i) => {
    const x = (i * 263.7) % 1600, y = (i * 97.3) % 380, r = (i % 5 === 0) ? 2.2 : 1.2;
    return `<circle cx="${x.toFixed(0)}" cy="${y.toFixed(0)}" r="${r}" fill="#fff" opacity="${0.25 + (i % 4) * 0.15}"/>`;
  }).join('');
  return `<svg class="sahne-sanat" viewBox="0 0 1600 900" preserveAspectRatio="xMidYMid slice">
    <defs>
      <linearGradient id="${kimlik}g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#090418"/><stop offset=".55" stop-color="#2A0F55"/><stop offset="1" stop-color="#4A1468"/></linearGradient>
      <linearGradient id="${kimlik}gunes" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFE36E"/><stop offset=".5" stop-color="#FF7A59"/><stop offset="1" stop-color="#E5247A"/></linearGradient>
      <linearGradient id="${kimlik}zemin" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#14062B"/><stop offset="1" stop-color="#05020C"/></linearGradient>
      <radialGradient id="${kimlik}hale" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#FF5FA2" stop-opacity=".55"/><stop offset="1" stop-color="#FF5FA2" stop-opacity="0"/></radialGradient>
      <clipPath id="${kimlik}kes"><circle cx="800" cy="420" r="230"/></clipPath>
    </defs>
    <rect width="1600" height="900" fill="url(#${kimlik}g)"/>
    ${yildizlar}
    <circle cx="800" cy="440" r="420" fill="url(#${kimlik}hale)"/>
    <g clip-path="url(#${kimlik}kes)"><rect x="560" y="190" width="480" height="480" fill="url(#${kimlik}gunes)"/>${seritler}</g>
    <path d="M0 600 L170 470 L300 540 L460 400 L620 560 L700 520 L800 600Z" fill="#1A0A38"/>
    <path d="M800 600 L930 500 L1050 560 L1210 420 L1360 530 L1480 470 L1600 540 L1600 600Z" fill="#1A0A38"/>
    <path d="M0 600 L240 540 L380 580 L520 520 L700 600Z" fill="#260E4C"/>
    <path d="M900 600 L1080 540 L1240 585 L1420 530 L1600 600Z" fill="#260E4C"/>
    <rect y="600" width="1600" height="300" fill="url(#${kimlik}zemin)"/>
    <g stroke="#53FC18" stroke-opacity=".55" stroke-width="2">${yatay}${dikey}</g>
    <rect y="597" width="1600" height="4" fill="#FF7AC0" opacity=".8"/>
  </svg>`;
}

// Küçük emote çizimi (temsilî)
function emote(tur = 0) {
  const renk = ['#FFC93C', '#53FC18', '#7AB8FF', '#FF7AC0'][tur % 4];
  const agiz = tur % 2 === 0 ? '<path d="M7 13.5c1.3 1.8 4.7 1.8 6 0" stroke="#2A1A00" stroke-width="1.6" fill="none" stroke-linecap="round"/>'
                             : '<ellipse cx="10" cy="13.8" rx="2.4" ry="1.8" fill="#2A1A00"/>';
  return `<svg class="emote" viewBox="0 0 20 20"><circle cx="10" cy="10" r="9" fill="${renk}"/><circle cx="7" cy="8.2" r="1.4" fill="#2A1A00"/><circle cx="13" cy="8.2" r="1.4" fill="#2A1A00"/>${agiz}</svg>`;
}

function avatar(harf, a, b, ek = '') {
  return `<div class="avatar ${ek}" style="background:linear-gradient(135deg,${a},${b})">${harf}</div>`;
}
function kucukKartlar() {
  const kartlar = [
    ['lofi_workshop', 'Late-night lofi & chill', '3.1K', 'linear-gradient(135deg,#0F2A4A,#1E6091 55%,#76C893)'],
    ['retro_rally', 'Rally: mountain stage', '5.7K', 'linear-gradient(135deg,#3A0CA3,#F72585 60%,#FFB703)'],
    ['chess_house', 'Blitz chess tournament', '1.2K', 'linear-gradient(135deg,#1B263B,#415A77 50%,#E0E1DD)'],
  ];
  return kartlar.map(([ad, baslik, sayi, zemin]) => `<div class="p-kucuk"><div class="resim" style="background:${zemin}"><b>LIVE</b><span>${sayi}</span></div>
    <div class="ad">${baslik}</div><div class="kat">${ad}</div></div>`).join('');
}

// Uygulama penceresi maketi (İngilizce arayüz metinleri, app/src/localization ile aynı). tema: 'siyah' | 'amoled' | 'beyaz'
function uygulamaPenceresi(tema = 'siyah', kimlik = 'p') {
  const kanallar = [
    ['pixelnomad', 'Software & Game Dev', '12.4K', 'P', '#7C3AED', '#EC4899', true],
    ['lofi_workshop', 'Music', '3.1K', 'L', '#0EA5E9', '#22D3EE'],
    ['night_code', 'Just Chatting', '842', 'N', '#F59E0B', '#EF4444'],
    ['retro_rally', 'Racing', '5.7K', 'R', '#10B981', '#84CC16'],
    ['chess_house', 'Chess', '1.2K', 'C', '#6366F1', '#3B82F6'],
    ['live_kitchen', 'Cooking', '', 'K', '#F97316', '#FACC15', false, true],
    ['mountain_road', 'Travel', '', 'M', '#14B8A6', '#0EA5E9', false, true],
  ];
  const yan = kanallar.map(([ad, kat, sayi, h, a, b, secili, kapali]) => `
    <div class="p-kanal ${secili ? 'secili' : ''} ${kapali ? 'kapali' : ''}">
      ${avatar(h, a, b)}
      <div class="yazi"><div class="ad">${ad}</div><div class="kat">${kapali ? 'Offline' : kat}</div></div>
      ${sayi ? `<div class="sayi"><i></i>${sayi}</div>` : ''}
    </div>`).join('');

  const r = (harf, renk) => `<span class="r" style="background:${renk}">${harf}</span>`;
  const mesajlar = [
    ['', 'mira_k', '#A5D6A7', 'just found this app, love it'],
    [r('S', '#D9468E'), 'gift_box', '#F06292', 'gifted 5 subs! ' + emote(2)],
    ['', 'tomasz', '#90CAF9', 'low latency mode is nice'],
    [r('M', '#00A8E8'), 'sea_breeze', '#4FC3F7', 'evening everyone!'],
    ['', 'pixelfan', '#FF8A65', 'the UI is so smooth ' + emote(0)],
    [r('V', '#E89F00'), 'lofi_workshop', '#FFD54F', 'is this built with egui?'],
    ['', 'coder42', '#81C784', 'zero stutter at 1080p60'],
    [r('O', '#8A5CF6'), 'blue_screen', '#9FA8FF', emote(1) + emote(1) + emote(2)],
    ['', 'ada.dev', '#F48FB1', 'theater mode is great'],
    [r('✓', '#1EB85A'), 'stream_lab', '#4DD0E1', 'where is the source code?'],
    ['', 'bert_t', '#CE93D8', 'added to favorites ' + emote(3)],
    ['', 'nightowl', '#FFB74D', 'gg'],
  ];
  const sohbet = mesajlar.map(([rozet, ad, renk, metin]) => `<div class="p-mesaj">${rozet}<b style="color:${renk}">${ad}</b>: ${metin}</div>`).join('');

  return `<div class="pencere ${tema}">
    <div class="p-baslik"><span class="logo">R</span>RustKicket<span class="bosluk"></span>
      <span class="dugme">${ikon('eksi')}</span><span class="dugme">${ikon('kare')}</span><span class="dugme">${ikon('carpi')}</span></div>
    <div class="p-ust">
      <span class="p-sekme aktif">${ikon('izgara')}Browse</span>
      <span class="p-sekme">${ikon('yildiz')}Favorites</span>
      <span class="p-sekme">${ikon('kalp')}Following</span>
      <span class="p-arama">${ikon('arama')}Search channels…</span>
      <span class="bosluk"></span>
      <span class="p-ikon">${ikon('ayar')}</span>
      <span class="p-giris">${ikon('kullanici')}Sign in <small>optional</small></span>
    </div>
    <div class="p-govde">
      <aside class="p-yan"><h6>${ikon('yildiz')}LOCAL FAVORITES</h6>${yan}</aside>
      <main class="p-orta">
        <div class="p-oynatici">${sahneSanati(kimlik)}
          <div class="p-canli"><b>LIVE</b><span>${ikon('goz')}12,418</span></div>
          <div class="p-kontrol">${ikon('duraklat')}${ikon('ses')}<span class="p-ses"></span><span class="bosluk"></span>
            <span class="rozet y">Stable</span><span class="rozet">1080p60</span>${ikon('kulaklik')}${ikon('tiyatro')}${ikon('tamEkran')}</div>
        </div>
        <div class="p-bilgi">${avatar('P', '#7C3AED', '#EC4899')}
          <div class="yazi"><div class="yayin">Late-night coding: a desktop UI in Rust</div>
            <div class="alt">pixelnomad · <span class="kat">Software &amp; Game Dev</span></div></div>
          <span class="dug">${ikon('yildiz')}Favorited</span>
        </div>
        <div class="p-benzer"><h5>LIVE · RECOMMENDED</h5><div class="sira">${kucukKartlar()}</div></div>
      </main>
      <aside class="p-sohbet"><header>STREAM CHAT ${ikon('kurallar')}</header>
        <div class="p-mesajlar">${sohbet}</div>
        <div class="p-yaz">${ikon('kilit')}Sign in to chat (optional)</div>
      </aside>
    </div>
  </div>`;
}

// Yazı tipi yüklenemezse görselde açıkça belli olsun (üretim betiği başlıktan yakalar)
document.fonts.ready.then(() => {
  const hatali = [...document.fonts].filter(f => f.status === 'error');
  if (hatali.length) {
    document.title = 'FONT-ERROR';
    document.body.insertAdjacentHTML('beforeend', '<div style="position:fixed;inset:0 0 auto 0;z-index:99;background:#e00;color:#fff;font:700 40px sans-serif;padding:20px">FONT FAILED TO LOAD</div>');
  } else {
    document.title = 'READY';
  }
});
