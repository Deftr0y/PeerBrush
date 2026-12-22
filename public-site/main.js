import { detectPlatform, safeAvailableDownload, latestRelease, availableDownloads } from './platform.js?release=v0.5.0&layout=42972213792163';
import './showcase.js';
import { renderHistory } from './releases.js?release=v0.5.0&layout=42972213792163';

const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
const views = {
  workspace: { caption: 'Workspace', alt: 'A mountain lake at sunset open in PeerBrush, with editable layers, masks and color effects.' },
  brush: { caption: 'Brush settings', alt: 'PeerBrush brush controls showing pressure, texture, taper and stroke settings.' },
  selection: { caption: 'Selection', alt: 'A mountain lake in PeerBrush with a rectangular selection around the sun and distant mountains.' },
  color: { caption: 'Color picker', alt: 'PeerBrush color picker with hue and saturation, channel controls and editable color values.' },
};
const tabs = [...document.querySelectorAll('[role="tab"]')];
const image = document.querySelector('#workspace-image');
const panel = document.querySelector('#screenshot-panel');
const dialog = document.querySelector('.image-dialog');
const dialogImage = document.querySelector('#dialog-image');
let activeView = 'workspace';

function selectView(tab) {
  activeView = tab.dataset.view;
  for (const item of tabs) {
    item.setAttribute('aria-selected', String(item === tab));
    item.tabIndex = item === tab ? 0 : -1;
  }
  const view = views[activeView];
  image.src = `assets/${activeView}-v2.png`;
  if (!reducedMotion.matches) {
    image.getAnimations().forEach(animation => animation.cancel());
    image.animate([{ opacity: .35, transform: 'scale(1.015)' }, { opacity: 1, transform: 'scale(1)' }], { duration: 380, easing: 'ease-out' });
  }
  image.alt = view.alt;
  panel.setAttribute('aria-labelledby', tab.id);
  for (const button of document.querySelectorAll('.screenshot-button, .expand-button')) {
    button.setAttribute('aria-label', `Enlarge ${activeView} screenshot`);
  }
}

const detected = detectPlatform({ platform: navigator.userAgentData?.platform || navigator.platform, userAgent: navigator.userAgent, maxTouchPoints: navigator.maxTouchPoints });
const platformDescriptions = { windows: 'x64 · Extract and run peerbrush.exe', linux: 'x64 · Built on Ubuntu 24.04', macos: 'Apple silicon · arm64 · Unsigned' };
const primaryDownload = document.querySelector('#primary-download');
const otherDownloads = document.querySelector('#other-downloads');
const platformList = document.querySelector('#platform-list');
function makeIcon(name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.classList.add('icon');
  svg.setAttribute('aria-hidden', 'true');
  const use = document.createElementNS('http://www.w3.org/2000/svg', 'use');
  use.setAttribute('href', `#${name}`);
  svg.append(use);
  return svg;
}
function downloadLink(platform, className='text-link') {
  const link = document.createElement('a');
  link.href = platform.url;
  link.className = className;
  link.append(makeIcon(platform.id), document.createTextNode(platform.name));
  link.setAttribute('aria-label', `Download PeerBrush for ${platform.name}, ${platform.architecture}, ${platform.releaseLabel || platform.name}`);
  return link;
}
function renderDownloads(build, available = build.platforms) {
  if (!Array.isArray(available) || !available.length || available.length > 3 || new Set(available.map(p => p.id)).size !== available.length || available.some(p => !platformDescriptions[p.id] || !safeAvailableDownload(p))) return false;
  const platforms = [...available].sort((a,b) => Number(b.id === detected)-Number(a.id === detected));
  const suggested = platforms.find(p => p.id === detected);
  if (suggested) {
    primaryDownload.href = suggested.url;
    primaryDownload.querySelector('span').textContent = `Download for ${suggested.name}`;
    primaryDownload.setAttribute('aria-label', `Download PeerBrush for ${suggested.name}, ${suggested.architecture}, ${suggested.releaseLabel || build.version}`);
    document.querySelector('#download-meta').textContent = suggested.channel === 'microsoft-store' ? `${suggested.releaseLabel} · Available now` : `${suggested.architecture === 'arm64' ? 'Apple silicon · ' : 'x64 · '}${(suggested.bytes/1e6).toFixed(1)} MB · ${suggested.releaseLabel || build.label || build.version}`;
  } else {
    primaryDownload.href = '#downloads';
    primaryDownload.querySelector('span').textContent = 'Choose a download';
    primaryDownload.setAttribute('aria-label', 'Choose an available platform download');
    document.querySelector('#download-meta').textContent = `${build.label || build.version} · Available for ${platforms.map(p => p.name).join(' and ')}`;
  }
  otherDownloads.replaceChildren();
  for (const platform of platforms.filter(p => p.id !== detected)) otherDownloads.append(downloadLink(platform));
  platformList.replaceChildren();
  for (const platform of platforms) {
    const row = document.createElement('div');
    row.className = `platform-row${platform.id === detected ? ' recommended' : ''}`;
    const info = document.createElement('div');
    info.className = 'platform-info';
    info.append(makeIcon(platform.id));
    const copy = document.createElement('div');
    const heading = document.createElement('h3');
    heading.textContent = platform.name;
    if (platform.id === detected) {
      const hint = document.createElement('span');
      hint.className = 'os-hint';
      hint.textContent = 'Suggested for this device';
      heading.append(hint);
    }
    const detail = document.createElement('p');
    detail.textContent = platform.description || platformDescriptions[platform.id];
    copy.append(heading, detail);
    info.append(copy);
    const size = document.createElement('span');
    size.className = 'package-size';
    size.textContent = platform.channel === 'microsoft-store' ? 'Version ' + platform.version : `${(platform.bytes/1e6).toFixed(1)} MB`;
    const link = downloadLink(platform, 'platform-download');
    link.replaceChildren(document.createTextNode(platform.channel === 'microsoft-store' ? 'Microsoft Store' : 'Download'), makeIcon('download'));
    row.append(info, size, link);
    platformList.append(row);
    if(platform.sha256) {
      const checksum=document.createElement('p');checksum.className='download-checksum';
      checksum.append(document.createTextNode(`${platform.name} SHA-256: `));
      const code=document.createElement('code');code.textContent=platform.sha256;checksum.append(code);platformList.append(checksum);
    }
  }
  document.querySelector('#build-label').textContent = build.label || build.version;
  if (typeof build.caution === 'string') document.querySelector('.download-caution').textContent = build.caution;
  try {
    const url = new URL(build.releaseUrl);
    if (url.hostname === 'github.com' && url.protocol === 'https:' && url.pathname.startsWith('/Deftr0y/PeerBrush/releases/tag/')) document.querySelector('#release-link').href = url.href;
  } catch { /* Keep the canonical release-list link. */ }
  return true;
}
async function loadDownloads() {
  let loaded = false;
  try {
    const feedUrl = new URL('./downloads.json', import.meta.url);
    feedUrl.search = new URL(import.meta.url).search;
    const response = await fetch(feedUrl, { cache: 'no-store' });
    if (response.ok) {const data=await response.json();renderHistory(data);const build=latestRelease(data);if(build)loaded=renderDownloads({ ...build, caution: data.caution || build.caution }, availableDownloads(data));}
  } catch { /* Keep the verified static download links when the feed is unavailable. */ }
  if (!loaded) document.querySelector('#build-label').textContent = "PeerBrush 0.5.0 \u00b7 Stable";
}
loadDownloads();

const progress = document.querySelector('.reading-progress');
let scrollScheduled = false;
function updateProgress() {
  const range = document.documentElement.scrollHeight - window.innerHeight;
  progress.style.transform = `scaleX(${range > 0 ? window.scrollY / range : 0})`;
  scrollScheduled = false;
}
window.addEventListener('scroll', () => {
  if (!scrollScheduled) { scrollScheduled = true; requestAnimationFrame(updateProgress); }
}, { passive: true });
window.addEventListener('resize', updateProgress);
updateProgress();

if ('IntersectionObserver' in window && !reducedMotion.matches) {
  const observer = new IntersectionObserver(entries => {
    for (const entry of entries) {
      if (entry.isIntersecting) {
        entry.target.classList.add('revealed');
        observer.unobserve(entry.target);
      }
    }
  }, { threshold: .08 });
  for (const section of document.querySelectorAll('.section-heading, .section-intro, .steps, .capabilities article, .contribution-grid article, .community-links, .showcase-frame, .video-frame, .gallery, .platform-list, .format-table, .status-capture, .mcp-call, .community-heading, .shortcuts, .development')) {
    section.classList.add('reveal');
    observer.observe(section);
  }
}

for (const tab of tabs) {
  tab.addEventListener('click', () => selectView(tab));
  tab.addEventListener('keydown', event => {
    let index = tabs.indexOf(tab);
    if (event.key === 'ArrowRight') index = (index + 1) % tabs.length;
    else if (event.key === 'ArrowLeft') index = (index - 1 + tabs.length) % tabs.length;
    else if (event.key === 'Home') index = 0;
    else if (event.key === 'End') index = tabs.length - 1;
    else return;
    event.preventDefault();
    tabs[index].focus();
    selectView(tabs[index]);
  });
}

for (const button of document.querySelectorAll('.screenshot-button, .expand-button')) {
  button.addEventListener('click', () => {
    dialogImage.src = image.src;
    dialogImage.alt = image.alt;
    document.querySelector('#dialog-caption').textContent = views[activeView].caption;
    dialog.showModal();
  });
}
document.querySelector('.close-dialog').addEventListener('click', () => dialog.close());
dialog.addEventListener('click', event => {
  const bounds = dialog.getBoundingClientRect();
  if (event.clientX < bounds.left || event.clientX > bounds.right || event.clientY < bounds.top || event.clientY > bounds.bottom) dialog.close();
});

for (const button of document.querySelectorAll('[data-copy]')) {
  button.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(button.dataset.copy);
      button.textContent = 'Copied';
      document.querySelector('#status').textContent = 'Development commands copied.';
      window.setTimeout(() => { button.textContent = 'Copy'; }, 2000);
    } catch {
      button.textContent = 'Select text';
      const range = document.createRange();
      range.selectNodeContents(button.parentElement.querySelector('code'));
      const selection = window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      document.querySelector('#status').textContent = 'Clipboard unavailable. Commands selected; use your copy shortcut.';
    }
  });
}
