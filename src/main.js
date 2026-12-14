import { invoke } from 'https://esm.sh/@tauri-apps/api@2.1.1/core';

const address = document.getElementById('address');
const homePage = document.getElementById('homePage');
const resultsPage = document.getElementById('resultsPage');
const resultsDiv = document.getElementById('results');

function showBrowser() {
  homePage.classList.add('hidden');
  resultsPage.classList.add('hidden');
  invoke('set_browser_bounds', { width: window.innerWidth, height: window.innerHeight - 56 });
}

function showHome() {
  homePage.classList.remove('hidden');
  resultsPage.classList.add('hidden');
  invoke('hide_browser');
}

async function navigateTo(url) {
  showBrowser();
  await invoke('navigate', { url });
  address.value = url;
}

function isUrl(text) {
  return text.includes('.') && !text.includes(' ');
}

async function handleInput(text) {
  text = text.trim();
  if (!text) return;
  if (isUrl(text)) {
    let url = text;
    if (!url.startsWith('http')) url = 'https://' + url;
    await navigateTo(url);
  } else {
    await doSearch(text);
  }
}

async function doSearch(q) {
  address.value = q;
  resultsDiv.innerHTML = '<p>در حال جستجو...</p>';
  resultsPage.classList.remove('hidden');
  homePage.classList.add('hidden');
  await invoke('hide_browser');
  try {
    const results = await invoke('search', { q });
    if (!results || results.length === 0) {
      resultsDiv.innerHTML = '<p>نتیجه‌ای پیدا نشد.</p>';
      return;
    }
    resultsDiv.innerHTML = '';
    results.forEach(r => {
      const card = document.createElement('div');
      card.className = 'result-card';
      card.innerHTML = `<h3></h3><span></span><p></p>`;
      card.querySelector('h3').textContent = r.title;
      card.querySelector('span').textContent = r.url;
      card.querySelector('p').textContent = r.snippet;
      card.onclick = () => navigateTo(r.url);
      resultsDiv.appendChild(card);
    });
  } catch (e) {
    resultsDiv.innerHTML = '<p>خطا در جستجو: ' + e + '</p>';
  }
}

document.getElementById('go').onclick = () => handleInput(address.value);
address.addEventListener('keydown', e => { if (e.key === 'Enter') handleInput(address.value); });
document.getElementById('homeGo').onclick = () => handleInput(document.getElementById('homeSearch').value);
document.getElementById('homeSearch').addEventListener('keydown', e => { if (e.key === 'Enter') handleInput(e.target.value); });
document.getElementById('back').onclick = () => invoke('go_back');
document.getElementById('forward').onclick = () => invoke('go_forward');
document.getElementById('reload').onclick = () => invoke('reload_page');
document.getElementById('home').onclick = () => showHome();
document.getElementById('closeResults').onclick = () => showHome();

document.querySelectorAll('.links a').forEach(a => {
  a.onclick = (e) => { e.preventDefault(); navigateTo(a.dataset.url); };
});

window.addEventListener('resize', () => {
  if (homePage.classList.contains('hidden') && resultsPage.classList.contains('hidden')) {
    invoke('set_browser_bounds', { width: window.innerWidth, height: window.innerHeight - 56 });
  }
});

showHome();
