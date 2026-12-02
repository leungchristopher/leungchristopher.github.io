(() => {
  const enabled = matchMedia('(hover: hover) and (pointer: fine) and (forced-colors: none)');
  if (!enabled.matches) return;

  const root = document.documentElement;
  const lens = document.createElement('div');
  lens.className = 'glass-pointer';
  lens.setAttribute('aria-hidden', 'true');
  document.body.append(lens);

  function hide() {
    press = null;
    root.classList.remove('has-glass-pointer');
  }

  const prose = 'p, li, h1, h2, h3, h4, h5, h6, pre, code, blockquote, figcaption, td, th, time';
  let press = null;

  function move(event) {
    if (!enabled.matches || event.pointerType !== 'mouse' || (event.buttons && !press) ||
        event.target.closest('input, textarea, select, [contenteditable], iframe')) {
      hide();
      return;
    }

    const x = event.clientX, y = event.clientY;
    const text = press !== null && Math.hypot(x - press.x, y - press.y) >= 3;
    lens.classList.toggle('text-pointer', text);
    lens.style.transform = 'translate(' + x + 'px,' + y + 'px)';
    root.classList.add('has-glass-pointer');
  }
  document.addEventListener('pointermove', move, {passive: true});

  document.addEventListener('pointerout', event => { if (!event.relatedTarget) hide(); });
  document.addEventListener('pointerdown', event => {
    const onText = event.pointerType === 'mouse' && event.button === 0 &&
      !event.target.closest('a[href], button, summary, input, textarea, select, [contenteditable]') &&
      Boolean(event.target.closest(prose));
    press = onText ? {x: event.clientX, y: event.clientY} : null;
    if (press) move(event);
    else hide();
  });
  window.addEventListener('pointerup', event => {
    press = null;
    if (event.target instanceof Element) move(event);
  });
  window.addEventListener('pointercancel', hide);
  document.addEventListener('keydown', hide);
  document.addEventListener('scroll', hide, true);
  window.addEventListener('blur', hide);
  enabled.addEventListener('change', hide);
})();
