// A Copy button on each <pre data-copy>. Without a clipboard (or scripts) the text is there to select.
(function () {
  if (!navigator.clipboard) return;
  document.querySelectorAll('pre[data-copy]').forEach(function (block) {
    const text = block.textContent;
    const box = document.createElement('div');
    const button = document.createElement('button');
    box.className = 'copy-box';
    button.type = 'button';
    button.className = 'copy-button';
    button.textContent = 'Copy';
    button.setAttribute('aria-live', 'polite');
    block.replaceWith(box);
    box.append(block, button);
    button.addEventListener('click', function () {
      navigator.clipboard.writeText(text).then(
        function () { button.textContent = 'Copied'; }, function () { button.textContent = 'Select and copy'; });
      setTimeout(function () { button.textContent = 'Copy'; }, 2000);
    });
  });
})();
