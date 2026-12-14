// WebKitGTK 2.52, which the AppImage bundles from Ubuntu 26.04, includes
// sibling content in the backdrop of a blurred element (WebKit bug 275819).
// The navbar blur is a sibling of the logo, search box and links, so it
// paints a glow around them. Replace it with an opaque tint on the AppImage.
(function () {
  'use strict';

  var CSS = [
    '.navbar::before{',
    '-webkit-backdrop-filter:none!important;backdrop-filter:none!important;',
    'background:rgba(2,6,23,.82);}'
  ].join('\n');

  function inject() {
    if (document.getElementById('tbx-appimage-fix')) {
      return;
    }
    var style = document.createElement('style');
    style.id = 'tbx-appimage-fix';
    style.textContent = CSS;
    (document.head || document.documentElement).appendChild(style);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', inject, { once: true });
  }
  else {
    inject();
  }
})();
