let currentUrl = '';
let autoHideSeconds = 3;
let hideTimer = null;

document.addEventListener('DOMContentLoaded', async () => {
  console.log('DOM loaded, waiting for Tauri API...');

  // Wait for Tauri API to be available
  await new Promise(resolve => {
    if (window.__TAURI__) {
      resolve();
    } else {
      const check = setInterval(() => {
        if (window.__TAURI__) {
          clearInterval(check);
          resolve();
        }
      }, 50);
    }
  });

  console.log('Tauri API available');

  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;

  const island = document.getElementById('dynamic-island');
  const settingsPanel = document.getElementById('settings-panel');
  const hideTimeInput = document.getElementById('hide-time');
  const saveSettingsBtn = document.getElementById('save-settings');
  const closeSettingsBtn = document.getElementById('close-settings');

  function showIsland(url) {
    console.log('showIsland called with:', url);
    currentUrl = url;
    island.classList.remove('hidden');
    island.classList.add('visible');

    if (hideTimer) clearTimeout(hideTimer);
    hideTimer = setTimeout(() => hideIsland(), autoHideSeconds * 1000);
  }

  function hideIsland() {
    island.classList.remove('visible');
    island.classList.add('hidden');
    if (hideTimer) clearTimeout(hideTimer);
    hideTimer = null;
    invoke('open_url', { url: '' });
  }

  function showSettings() {
    settingsPanel.classList.remove('hidden');
    hideTimeInput.value = autoHideSeconds;
  }

  function hideSettings() {
    settingsPanel.classList.add('hidden');
  }

  island.addEventListener('click', () => {
    console.log('Island clicked, URL:', currentUrl);
    if (currentUrl) {
      invoke('open_url', { url: currentUrl });
    }
  });

  saveSettingsBtn.addEventListener('click', async () => {
    const seconds = parseInt(hideTimeInput.value, 10);
    if (seconds >= 1 && seconds <= 10) {
      autoHideSeconds = seconds;
      await invoke('update_settings', { seconds });
      hideSettings();
    }
  });

  closeSettingsBtn.addEventListener('click', () => {
    hideSettings();
  });

  try {
    await listen('url-detected', (event) => {
      console.log('url-detected event received:', event.payload);
      showIsland(event.payload.url);
    });
    console.log('Listener registered for url-detected');
  } catch (e) {
    console.error('Failed to register listener:', e);
  }

  try {
    await listen('show-settings', () => {
      console.log('show-settings event received');
      showSettings();
    });
  } catch (e) {
    console.error('Failed to register show-settings listener:', e);
  }

  try {
    const settings = await invoke('get_settings');
    autoHideSeconds = settings.auto_hide_seconds;
    console.log('Settings loaded:', settings);
  } catch (e) {
    console.error('Failed to load settings:', e);
  }

  // 测试：页面加载后显示灵动岛验证是否正常
  setTimeout(() => {
    console.log('Testing island visibility...');
    showIsland('https://test.example.com');
  }, 500);
});
