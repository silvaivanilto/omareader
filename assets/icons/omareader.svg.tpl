<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512">
  <title>Omareader</title>
  <desc>A dark tile, as Foot's and Hype's, with an open book on it in the main color, lines of text on its pages, and a bookmark ribbon in the highlight color, each piece with a hard shadow.</desc>
  <defs>
    <linearGradient id="main" x1="0" y1="0" x2="1" y2="1">
      <stop stop-color="{{ icon_main }}"/>
      <stop offset="1" stop-color="{{ icon_main_end }}"/>
    </linearGradient>
  </defs>
  <g transform="translate(256 256) scale(1.2) translate(-256 -256)">
    <!-- The tile; one hard shadow, as Hype's slides. -->
    <rect x="84" y="84" width="344" height="344" rx="26" fill="{{ icon_shadow }}" transform="translate(0 8)"/>
    <rect x="84" y="84" width="344" height="344" rx="26" fill="{{ icon_body }}" stroke="{{ icon_edge }}" stroke-width="3"/>
    <!-- The open book: two pages meeting at the spine. -->
    <g fill="{{ icon_shadow }}" transform="translate(0 6)">
      <path d="M128 168Q128 156 140 156Q206 158 248 186V352Q206 326 140 324Q128 324 128 312Z"/>
      <path d="M384 168Q384 156 372 156Q306 158 264 186V352Q306 326 372 324Q384 324 384 312Z"/>
    </g>
    <g fill="url(#main)">
      <path d="M128 168Q128 156 140 156Q206 158 248 186V352Q206 326 140 324Q128 324 128 312Z"/>
      <path d="M384 168Q384 156 372 156Q306 158 264 186V352Q306 326 372 324Q384 324 384 312Z"/>
    </g>
    <!-- Lines of text, cut into the pages in the tile's color. -->
    <g fill="{{ icon_body }}" opacity=".55">
      <rect x="152" y="196" width="72" height="10" rx="5" transform="rotate(9 188 201)"/>
      <rect x="152" y="230" width="72" height="10" rx="5" transform="rotate(9 188 235)"/>
      <rect x="152" y="264" width="56" height="10" rx="5" transform="rotate(9 180 269)"/>
      <rect x="288" y="232" width="72" height="10" rx="5" transform="rotate(-9 324 235)"/>
      <rect x="288" y="264" width="56" height="10" rx="5" transform="rotate(-9 316 269)"/>
    </g>
    <!-- The bookmark ribbon over the right page. -->
    <path d="M318 140H350V214L334 201L318 214Z" fill="{{ icon_mark }}"/>
  </g>
</svg>
