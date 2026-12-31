(() => {
  'use strict';

  const $ = (selector, root = document) => root.querySelector(selector);
  const $$ = (selector, root = document) => Array.from(root.querySelectorAll(selector));

  const app = $('#app');
  const appLogo = $('#appLogo');
  const rail = $('#rail');
  const content = $('#content');
  const triggerBtn = $('#triggerBtn');
  const titleThemeBtn = $('#titleThemeBtn');
  const themeIconUse = $('#themeIconUse');
  const themeLabel = $('#themeLabel');
  const powerBtn = $('#powerBtn');
  const heroTitle = $('#heroTitle');
  const heroSub = $('#heroSub');
  const heroStatus = $('#heroStatus');
  const rescanBtn = $('#rescanBtn');
  const stats = $('#stats');
  const thumbsCaption = $('#thumbsCaption');
  const thumbMeter = $('#thumbMeter');
  const watchingEmpty = $('#watchingEmpty');
  const copyAddressBtn = $('#copyAddressBtn');
  const palette = $('#palette');
  const paletteInput = $('#paletteInput');
  const paletteResults = $('#paletteResults');
  const paletteCount = $('#paletteCount');
  const toast = $('#toast');
  const activitySearch = $('#activitySearch');
  const activityLog = $('#activityLog');
  const activityEmpty = $('#activityEmpty');
  const updateNote = $('#updateNote');
  const checkUpdatesBtn = $('#checkUpdatesBtn');
  const stage = $('#stage');
  const stageWrap = $('#stageWrap');
  const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

  const state = {
    running: true,
    theme: 'dark',
    page: 'inicio',
    filter: 'all',
    updateChecking: false
  };

  const params = new URLSearchParams(window.location.search);
  const hash = window.location.hash.replace(/^#/, '');
  const preview = params.get('preview') || (hash.startsWith('preview-') ? hash.slice('preview-'.length) : '');
  const targets = [3, 2, 3, 6];
  let lastFocus = null;
  let filtered = [];
  let catalogSize = 0;
  let selectedIndex = -1;
  let countFrame = 0;
  let updateTimer = 0;
  let toastTimer = 0;
  let toastStart = 0;
  let toastRemaining = 2600;

  // ---------- Utilidades ----------

  function escapeHtml(value) {
    return String(value)
      .replaceAll('&', '&amp;')
      .replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;')
      .replaceAll('"', '&quot;')
      .replaceAll("'", '&#039;');
  }

  function normalize(value) {
    return String(value ?? '')
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .toLowerCase()
      .replace(/\s+/g, ' ')
      .trim();
  }

  function plural(count, singular, pluralForm) {
    return `${count} ${count === 1 ? singular : pluralForm}`;
  }

  function focusElement(element) {
    if (element && document.contains(element) && typeof element.focus === 'function' && !element.disabled) {
      element.focus();
    }
  }

  function fitStage() {
    if (document.body.classList.contains('preview-mode')) {
      return;
    }

    const scale = Math.min(1, stageWrap.clientWidth / 1180);
    stage.style.transform = `scale(${scale})`;
    stageWrap.style.height = `${720 * scale}px`;
  }

  // ---------- Tema ----------

  function applyTheme(theme) {
    state.theme = theme;
    app.dataset.theme = theme;
    const dark = theme === 'dark';
    themeIconUse.setAttribute('href', dark ? '#i-sun' : '#i-moon');
    themeLabel.textContent = dark ? 'Claro' : 'Oscuro';
    titleThemeBtn.setAttribute('aria-label', dark ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro');
  }

  function toggleTheme() {
    applyTheme(state.theme === 'dark' ? 'light' : 'dark');
  }

  // ---------- Servidor y cifras ----------

  function setRunning(running, { animate = true } = {}) {
    state.running = running;
    app.dataset.running = String(running);
    appLogo.src = running ? 'assets/logo.png' : 'assets/logo-off.png';
    powerBtn.classList.toggle('on', running);
    powerBtn.setAttribute('aria-pressed', String(running));
    powerBtn.setAttribute('aria-label', running ? 'Detener servidor' : 'Iniciar servidor');
    heroTitle.textContent = running ? 'Compartiendo en la red' : 'Detenido';
    heroSub.textContent = running
      ? 'Las TVs de la casa ven «VibeDLNA - Sala» como servidor DLNA.'
      : 'Toca el botón para volver a compartir. Las TVs dejan de verlo en segundos.';
    heroStatus.textContent = running ? 'Anunciando cada 60 s' : 'Sin anunciar';
    rescanBtn.disabled = !running;
    watchingEmpty.textContent = running
      ? 'Nadie está viendo nada ahora.'
      : 'El servidor está detenido: las TVs no ven las carpetas.';
    thumbsCaption.textContent = running ? 'de 8 miniaturas listas' : 'miniaturas';
    stats.classList.toggle('is-off', !running);
    thumbMeter.hidden = !running;

    const valueElements = $$('strong[data-target]', stats);
    cancelAnimationFrame(countFrame);

    if (!running) {
      valueElements.forEach((element) => {
        element.textContent = '—';
      });
      return;
    }

    if (!animate || reduceMotion.matches) {
      valueElements.forEach((element, index) => {
        element.textContent = String(targets[index]);
      });
      return;
    }

    const startedAt = performance.now();
    const duration = 360;
    const frame = (now) => {
      const progress = Math.min(1, (now - startedAt) / duration);
      const eased = 1 - Math.pow(1 - progress, 3);
      valueElements.forEach((element, index) => {
        element.textContent = String(Math.round(targets[index] * eased));
      });
      if (progress < 1) {
        countFrame = requestAnimationFrame(frame);
      }
    };
    countFrame = requestAnimationFrame(frame);
  }

  // ---------- Avisos ----------

  function hideToast() {
    window.clearTimeout(toastTimer);
    toast.classList.remove('is-visible');
    toast.setAttribute('aria-hidden', 'true');
  }

  function scheduleToast() {
    window.clearTimeout(toastTimer);
    toastStart = performance.now();
    toastTimer = window.setTimeout(hideToast, Math.max(0, toastRemaining));
  }

  function showToast(message) {
    toast.textContent = message;
    toast.setAttribute('aria-hidden', 'false');
    toast.classList.add('is-visible');
    toastRemaining = 2600;
    scheduleToast();
  }

  toast.addEventListener('mouseenter', () => {
    if (!toast.classList.contains('is-visible')) {
      return;
    }

    window.clearTimeout(toastTimer);
    const elapsed = performance.now() - toastStart;
    toastRemaining = Math.max(0, toastRemaining - elapsed);
  });

  toast.addEventListener('mouseleave', () => {
    if (toast.classList.contains('is-visible')) {
      scheduleToast();
    }
  });

  toast.addEventListener('click', hideToast);

  function copyAddress() {
    const url = 'http://192.168.1.20:8210/description.xml';
    try {
      navigator.clipboard?.writeText(url).catch(() => {});
    } catch {
      // El mockup no necesita portapapeles real.
    }

    showToast('Dirección copiada');
  }

  // ---------- Navegación ----------

  function navigateTo(page, { focusNav = false } = {}) {
    if (!$(`.page[data-page="${page}"]`)) {
      return;
    }

    state.page = page;
    $$('.page', content).forEach((section) => {
      const active = section.dataset.page === page;
      section.classList.toggle('is-active', active);
      section.hidden = !active;
    });
    $$('.nav-item', rail).forEach((item) => {
      const active = item.dataset.page === page;
      item.classList.toggle('is-active', active);
      if (active) {
        item.setAttribute('aria-current', 'page');
      } else {
        item.removeAttribute('aria-current');
      }
    });
    content.scrollTop = 0;

    if (focusNav) {
      $(`.nav-item[data-page="${page}"]`, rail)?.focus();
    }
  }

  $$('.nav-item', rail).forEach((item) => {
    item.addEventListener('click', () => navigateTo(item.dataset.page));
  });

  $$('[data-goto]', app).forEach((button) => {
    button.addEventListener('click', () => navigateTo(button.dataset.goto, { focusNav: true }));
  });

  // ---------- Actividad ----------

  function applyLogFilter() {
    const query = normalize(activitySearch.value);
    let visible = 0;
    $$('.log-row', activityLog).forEach((row) => {
      const kindMatches = state.filter === 'all' || row.dataset.kind === state.filter;
      const textMatches = query.length === 0 || normalize(row.textContent).includes(query);
      const show = kindMatches && textMatches;
      row.hidden = !show;
      if (show) {
        visible++;
      }
    });

    activityLog.hidden = visible === 0;
    activityEmpty.hidden = visible !== 0;
    if (visible === 0) {
      activityEmpty.textContent = query.length > 0
        ? `Nada coincide con «${activitySearch.value.trim()}».`
        : 'Nada coincide con el filtro.';
    }
  }

  $$('.pill[data-filter]', app).forEach((pill) => {
    pill.addEventListener('click', () => {
      state.filter = pill.dataset.filter;
      $$('.pill[data-filter]', app).forEach((other) => {
        other.setAttribute('aria-pressed', String(other === pill));
      });
      applyLogFilter();
    });
  });

  activitySearch.addEventListener('input', applyLogFilter);

  // ---------- Interruptores y acciones de ejemplo ----------

  $$('.switch', app).forEach((button) => {
    button.addEventListener('click', () => {
      const on = button.getAttribute('aria-checked') === 'true';
      if (button.dataset.media && on) {
        const others = $$('.switch[data-media]', app).filter(
          (other) => other !== button && other.getAttribute('aria-checked') === 'true'
        );
        if (others.length === 0) {
          showToast('Deja al menos un tipo de archivo activo.');
          return;
        }
      }

      button.setAttribute('aria-checked', String(!on));
    });
  });

  $$('[data-toast]', app).forEach((button) => {
    button.addEventListener('click', () => showToast(button.dataset.toast));
  });

  powerBtn.addEventListener('click', () => setRunning(!state.running));
  copyAddressBtn.addEventListener('click', copyAddress);
  rescanBtn.addEventListener('click', () => {
    if (state.running) {
      showToast('Reescaneando');
    }
  });

  function startUpdateCheck() {
    if (state.updateChecking) {
      return;
    }

    state.updateChecking = true;
    checkUpdatesBtn.disabled = true;
    checkUpdatesBtn.textContent = 'Revisando…';
    updateNote.textContent = 'Comprobando actualizaciones en GitHub…';
    window.clearTimeout(updateTimer);
    updateTimer = window.setTimeout(() => {
      state.updateChecking = false;
      checkUpdatesBtn.disabled = false;
      checkUpdatesBtn.textContent = 'Buscar ahora';
      const now = new Date();
      const hours = String(now.getHours()).padStart(2, '0');
      const minutes = String(now.getMinutes()).padStart(2, '0');
      updateNote.textContent = `Revisado hoy a las ${hours}:${minutes} · estás al día`;
    }, 700);
  }

  checkUpdatesBtn.addEventListener('click', startUpdateCheck);

  // ---------- Menú de comandos ----------

  function getCommands() {
    return [
      { id: 'nav.inicio', group: 'Ir', title: 'Inicio', keywords: 'inicio hogar principal resumen estado servidor home' },
      { id: 'nav.carpetas', group: 'Ir', title: 'Carpetas', keywords: 'carpetas biblioteca archivos compartir videos musica imagenes' },
      { id: 'nav.reproductores', group: 'Ir', title: 'Reproductores', keywords: 'reproductores television tv equipos clientes players dispositivos' },
      { id: 'nav.actividad', group: 'Ir', title: 'Actividad', keywords: 'actividad registro historial log eventos movimientos' },
      { id: 'nav.opciones', group: 'Ir', title: 'Opciones', keywords: 'opciones ajustes configuracion preferencias settings' },
      {
        id: 'server.toggle',
        group: 'Servidor',
        title: state.running ? 'Detener servidor' : 'Iniciar servidor',
        keywords: state.running ? 'servidor detener apagar parar stop' : 'servidor encender iniciar prender compartir start'
      },
      { id: 'server.copy', group: 'Servidor', title: 'Copiar dirección', keywords: 'copiar direccion url enlace servidor' },
      { id: 'server.rescan', group: 'Servidor', title: 'Reescanear biblioteca', keywords: 'reescanear escanear actualizar biblioteca archivos' },
      { id: 'folders.add', group: 'Servidor', title: 'Agregar carpeta', keywords: 'agregar anadir carpeta compartir biblioteca' },
      {
        id: 'app.theme',
        group: 'Sistema',
        title: state.theme === 'dark' ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro',
        keywords: state.theme === 'dark'
          ? 'tema claro apariencia color cambiar aclarar'
          : 'tema oscuro apariencia color cambiar oscurecer'
      },
      { id: 'app.updates', group: 'Sistema', title: 'Buscar actualizaciones', keywords: 'buscar actualizaciones actualizar version github update' }
    ];
  }

  function scoreToken(token, title, titleWords, keywords, keywordWords, group) {
    if (title === token) {
      return 120;
    }

    if (title.startsWith(token)) {
      return 80;
    }

    if (titleWords.some((word) => word.startsWith(token))) {
      return 55;
    }

    // Las coincidencias a mitad de palabra solo se aceptan desde cuatro letras para que
    // «car» no arrastre «Buscar actualizaciones».
    if (token.length >= 4 && title.includes(token)) {
      return 35;
    }

    if (keywordWords.some((word) => word.startsWith(token))) {
      return 25;
    }

    if (token.length >= 4 && keywords.includes(token)) {
      return 12;
    }

    return group.includes(token) ? 8 : 0;
  }

  function filterCommands(commands, query) {
    const normalizedQuery = normalize(query);
    if (normalizedQuery.length === 0) {
      return commands;
    }

    const tokens = normalizedQuery.split(' ').filter(Boolean);
    const matches = [];
    commands.forEach((command, index) => {
      const title = normalize(command.title);
      const keywords = normalize(command.keywords);
      const group = normalize(command.group);
      const titleWords = title.split(' ').filter(Boolean);
      const keywordWords = keywords.split(' ').filter(Boolean);
      let score = 0;
      for (const token of tokens) {
        const tokenScore = scoreToken(token, title, titleWords, keywords, keywordWords, group);
        if (tokenScore === 0) {
          score = 0;
          break;
        }
        score += tokenScore;
      }

      if (score > 0) {
        matches.push({ command, index, score });
      }
    });

    return matches
      .sort((left, right) => right.score - left.score || left.index - right.index)
      .map((match) => match.command);
  }

  function updatePaletteCount() {
    paletteCount.textContent = filtered.length === catalogSize
      ? plural(catalogSize, 'comando', 'comandos')
      : `${filtered.length} de ${plural(catalogSize, 'comando', 'comandos')}`;
  }

  function syncSelection() {
    $$('.palette-row', paletteResults).forEach((row, index) => {
      row.setAttribute('aria-selected', String(index === selectedIndex));
    });

    if (selectedIndex >= 0 && selectedIndex < filtered.length) {
      paletteInput.setAttribute('aria-activedescendant', `cmd-${selectedIndex}`);
    } else {
      paletteInput.removeAttribute('aria-activedescendant');
    }
  }

  function renderPalette(query) {
    if (filtered.length === 0) {
      paletteResults.innerHTML = `<div class="palette-empty" role="status"><strong>Sin resultados para «${escapeHtml(query.trim())}»</strong><span>Prueba con «carpetas», «servidor» o «tema».</span></div>`;
      paletteInput.removeAttribute('aria-activedescendant');
      return;
    }

    paletteResults.innerHTML = filtered.map((command, index) => `
      <button class="palette-row" id="cmd-${index}" type="button" role="option" tabindex="-1" aria-selected="${index === selectedIndex}" data-index="${index}">
        <span class="row-title">${escapeHtml(command.title)}</span>
        <span class="row-group">${escapeHtml(command.group.toUpperCase())}</span>
      </button>
    `).join('');
    syncSelection();
  }

  function refreshPalette() {
    const all = getCommands();
    catalogSize = all.length;
    filtered = filterCommands(all, paletteInput.value);
    selectedIndex = filtered.length > 0 ? 0 : -1;
    renderPalette(paletteInput.value);
    updatePaletteCount();
  }

  function moveSelection(delta) {
    if (filtered.length === 0) {
      return;
    }

    const current = selectedIndex < 0 ? 0 : selectedIndex;
    const next = Math.min(filtered.length - 1, Math.max(0, current + delta));
    if (next !== selectedIndex) {
      selectedIndex = next;
      syncSelection();
    }
  }

  function openPalette() {
    if (!palette.hidden) {
      paletteInput.focus();
      return;
    }

    lastFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    hideToast();
    palette.hidden = false;
    rail.inert = true;
    content.inert = true;
    triggerBtn.setAttribute('aria-expanded', 'true');
    paletteInput.value = '';
    refreshPalette();
    paletteInput.focus();
  }

  function closePalette(restoreFocus = true) {
    if (palette.hidden) {
      return;
    }

    palette.hidden = true;
    rail.inert = false;
    content.inert = false;
    triggerBtn.setAttribute('aria-expanded', 'false');
    const target = lastFocus;
    lastFocus = null;
    if (restoreFocus) {
      focusElement(target);
    }
  }

  function togglePalette() {
    if (palette.hidden) {
      openPalette();
    } else {
      closePalette();
    }
  }

  function executeCommand(command) {
    const target = lastFocus;
    closePalette(false);

    switch (command.id) {
      case 'nav.inicio':
        navigateTo('inicio', { focusNav: true });
        break;
      case 'nav.carpetas':
        navigateTo('carpetas', { focusNav: true });
        break;
      case 'nav.reproductores':
        navigateTo('reproductores', { focusNav: true });
        break;
      case 'nav.actividad':
        navigateTo('actividad', { focusNav: true });
        break;
      case 'nav.opciones':
        navigateTo('opciones', { focusNav: true });
        break;
      case 'server.toggle':
        setRunning(!state.running);
        focusElement(target);
        break;
      case 'server.copy':
        copyAddress();
        focusElement(target);
        break;
      case 'server.rescan':
        if (state.running) {
          showToast('Reescaneando');
        }
        focusElement(target);
        break;
      case 'folders.add':
        showToast('Carpeta agregada');
        focusElement(target);
        break;
      case 'app.theme':
        toggleTheme();
        focusElement(target);
        break;
      case 'app.updates':
        navigateTo('opciones', { focusNav: true });
        startUpdateCheck();
        break;
      default:
        focusElement(target);
    }
  }

  function executeSelected() {
    if (selectedIndex < 0 || selectedIndex >= filtered.length) {
      return;
    }

    executeCommand(filtered[selectedIndex]);
  }

  paletteInput.addEventListener('input', refreshPalette);
  paletteInput.addEventListener('keydown', (event) => {
    switch (event.key) {
      case 'ArrowDown':
        event.preventDefault();
        moveSelection(1);
        break;
      case 'ArrowUp':
        event.preventDefault();
        moveSelection(-1);
        break;
      case 'PageDown':
        event.preventDefault();
        moveSelection(5);
        break;
      case 'PageUp':
        event.preventDefault();
        moveSelection(-5);
        break;
      case 'Enter':
        event.preventDefault();
        executeSelected();
        break;
      case 'Tab':
        // El foco no sale del buscador: el menú sigue siendo modal con teclado.
        event.preventDefault();
        break;
      default:
        break;
    }
  });

  paletteResults.addEventListener('mouseover', (event) => {
    const row = event.target.closest('.palette-row');
    if (!row) {
      return;
    }

    const index = Number(row.dataset.index);
    if (Number.isInteger(index) && index !== selectedIndex) {
      selectedIndex = index;
      syncSelection();
    }
  });

  paletteResults.addEventListener('mousedown', (event) => {
    if (event.target.closest('.palette-row')) {
      event.preventDefault();
    }
  });

  paletteResults.addEventListener('click', (event) => {
    const row = event.target.closest('.palette-row');
    if (!row) {
      return;
    }

    selectedIndex = Number(row.dataset.index);
    executeSelected();
  });

  palette.addEventListener('click', (event) => {
    if (event.target === palette) {
      closePalette();
    }
  });

  document.addEventListener('keydown', (event) => {
    if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === 'k') {
      event.preventDefault();
      togglePalette();
      return;
    }

    if (event.key === 'Escape' && !palette.hidden) {
      event.preventDefault();
      closePalette();
    }
  });

  triggerBtn.addEventListener('click', openPalette);
  titleThemeBtn.addEventListener('click', () => {
    if (!palette.hidden) {
      closePalette(false);
    }
    toggleTheme();
  });

  // Controles fuera de la ventana.
  $('#openPaletteBtn').addEventListener('click', openPalette);
  $('#toggleThemeBtn').addEventListener('click', () => {
    if (!palette.hidden) {
      closePalette(false);
    }
    toggleTheme();
  });
  $('#showToastBtn').addEventListener('click', () => {
    if (!palette.hidden) {
      closePalette(false);
    }
    showToast('Configuración guardada');
  });

  // ---------- Arranque y modo captura ----------

  if (preview) {
    document.body.classList.add('preview-mode');
  }

  applyTheme(preview && preview.includes('light') ? 'light' : 'dark');
  setRunning(true, { animate: false });
  navigateTo('inicio');
  applyLogFilter();

  if (preview && preview.startsWith('palette')) {
    openPalette();
    if (preview.includes('light')) {
      paletteInput.value = 'servidor';
      refreshPalette();
    }
  }

  if (!preview) {
    new ResizeObserver(fitStage).observe(stageWrap);
    window.addEventListener('resize', fitStage);
    fitStage();
  }
})();
