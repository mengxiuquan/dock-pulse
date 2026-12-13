/* ==========================================================================
   金属 / CNC 铝 / 黑钛机甲流派高精 SVG 物理建模组件（v2 精修定稿版）
   包含：02 机械翻页拉丝铝表、03 实验室铝阶梯亚克力、06 黑钛机甲熔岩琥珀
   ========================================================================== */
(function (global) {
  const DockDesign = (global.DockDesign = global.DockDesign || {});
  const renderers = (DockDesign.renderers = DockDesign.renderers || {});

  function renderMicroScrew(cx, cy, r, tone) {
    const isCopper = tone === "copper";
    const outer = isCopper ? "#111214" : "#8F969E";
    const fill = isCopper ? "#9B7B56" : "#CFD4D9";
    const hi = isCopper ? "#D9B88C" : "#F5F7F9";
    const slot = isCopper ? "#3B2B1A" : "#6E757E";
    return `
      <g>
        <circle cx="${cx}" cy="${cy}" r="${(r + 0.9).toFixed(1)}" fill="${outer}" opacity="0.65"/>
        <circle cx="${cx}" cy="${cy}" r="${r}" fill="${fill}" stroke="${hi}" stroke-width="0.6"/>
        <line x1="${(cx - r * 0.62).toFixed(1)}" y1="${(cy - r * 0.48).toFixed(1)}" x2="${(cx + r * 0.62).toFixed(1)}" y2="${(cy + r * 0.48).toFixed(1)}" stroke="${slot}" stroke-width="0.95" stroke-linecap="round"/>
      </g>
    `;
  }

  /**
   * 02 机械翻页 · 拉丝铝表
   * 精修要点：
   * - 机身叠微米横向金属拉丝肌理（feTurbulence + 裁剪）
   * - 左表冠宝石镜头去除多余小圆点，保持深邃 Leica 式光学镜膜弧光
   */
  renderers.flip_clock = function (ctx) {
    const { mode, env, t, notify } = ctx;
    const gem = DockDesign.getGemPalette(mode);
    const uid = `flp_${ctx.uid}`;
    const isDark = env === "dark" || env === "ide";

    const chassisPath = [
      "M 66,22 L 502,22",
      "A 43,43 0 0 1 502,108",
      "L 354,108",
      "C 344,108 338,122 328,122",
      "L 240,122",
      "C 230,122 224,108 214,108",
      "L 66,108",
      "A 43,43 0 0 1 66,22 Z"
    ].join(" ");

    const knurlLines = [];
    for (let i = 0; i < 60; i++) {
      const a = (i / 60) * Math.PI * 2;
      const x1 = 68 + Math.cos(a) * 29.8;
      const y1 = 65 + Math.sin(a) * 29.8;
      const x2 = 68 + Math.cos(a) * 32.3;
      const y2 = 65 + Math.sin(a) * 32.3;
      knurlLines.push(`<line x1="${x1.toFixed(1)}" y1="${y1.toFixed(1)}" x2="${x2.toFixed(1)}" y2="${y2.toFixed(1)}" stroke="${i % 2 === 0 ? "#6C737B" : "#F3F5F7"}" stroke-width="1.15"/>`);
    }

    const bezelTicks = [];
    for (let i = 0; i < 12; i++) {
      const a = (i / 12) * Math.PI * 2;
      const x1 = 68 + Math.cos(a) * 23.2;
      const y1 = 65 + Math.sin(a) * 23.2;
      const x2 = 68 + Math.cos(a) * 27.4;
      const y2 = 65 + Math.sin(a) * 27.4;
      bezelTicks.push(`<line x1="${x1.toFixed(1)}" y1="${y1.toFixed(1)}" x2="${x2.toFixed(1)}" y2="${y2.toFixed(1)}" stroke="#4B5158" stroke-width="1"/>`);
    }

    const gpuScale = [];
    for (let i = 0; i < 19; i++) {
      const x = 197 + i * 3.05;
      const isCenter = i === 9;
      const h = isCenter ? 6.5 : i % 3 === 0 ? 4.2 : 2.6;
      gpuScale.push(`<line x1="${x.toFixed(1)}" y1="${(92 - h).toFixed(1)}" x2="${x.toFixed(1)}" y2="92" stroke="${isCenter ? "#E87A3E" : "#A0785A"}" stroke-width="${isCenter ? "1.35" : "0.85"}" opacity="${isCenter ? "1" : "0.78"}"/>`);
    }

    const eqBars = t.eq.slice(0, 6).map((v, i) => {
      const h = Math.round(12 + v * 26);
      const x = 463 + i * 7.6;
      const y = 70 - h / 2;
      return `
        <rect x="${x.toFixed(1)}" y="46" width="3" height="44" rx="1.5" fill="#2A2825"/>
        <rect class="eq-bar" x="${x.toFixed(1)}" y="${y.toFixed(1)}" width="3" height="${h}" rx="1.5" fill="url(#${uid}_tungsten)"/>
      `;
    }).join("");

    function flipWindow(x, y, w, h, value, extraBottom) {
      const midY = y + h / 2;
      return `
        <g>
          <rect x="${x - 1.5}" y="${y - 1.5}" width="${w + 3}" height="${h + 3}" rx="7.5" fill="#7D848C" opacity="0.52"/>
          <rect x="${x}" y="${y}" width="${w}" height="${h}" rx="6" fill="#0B0C0E"/>
          <path d="M ${x + 1.5},${y + 5.5} Q ${x + 1.5},${y + 1.5} ${x + 5.5},${y + 1.5} L ${x + w - 5.5},${y + 1.5} Q ${x + w - 1.5},${y + 1.5} ${x + w - 1.5},${y + 5.5} L ${x + w - 1.5},${midY - 0.7} L ${x + 1.5},${midY - 0.7} Z" fill="url(#${uid}_leafTop)"/>
          <path d="M ${x + 1.5},${midY + 0.8} L ${x + w - 1.5},${midY + 0.8} L ${x + w - 1.5},${y + h - 7.5} Q ${x + w - 1.5},${y + h - 3.5} ${x + w - 5.5},${y + h - 3.5} L ${x + 5.5},${y + h - 3.5} Q ${x + 1.5},${y + h - 3.5} ${x + 1.5},${y + h - 7.5} Z" fill="url(#${uid}_leafBot)"/>
          <line x1="${x + 5}" y1="${y + h - 1.6}" x2="${x + w - 5}" y2="${y + h - 1.6}" stroke="#35383E" stroke-width="1"/>
          <text x="${x + w / 2}" y="${midY + 8.5}" text-anchor="middle" class="hud-flip-value tnum" font-size="23" fill="#F1F4F7">${value}</text>
          <line x1="${x + 1.5}" y1="${midY}" x2="${x + w - 1.5}" y2="${midY}" stroke="rgba(8,9,11,0.78)" stroke-width="1.3"/>
          <line x1="${x + 1.5}" y1="${midY + 1.1}" x2="${x + w - 1.5}" y2="${midY + 1.1}" stroke="rgba(255,255,255,0.08)" stroke-width="0.6"/>
          <rect x="${x + 1.5}" y="${midY - 4}" width="2.4" height="8" rx="1" fill="#636972"/>
          <rect x="${x + w - 3.9}" y="${midY - 4}" width="2.4" height="8" rx="1" fill="#636972"/>
          ${extraBottom || ""}
          <rect x="${x - 0.5}" y="${y - 0.5}" width="${w + 1}" height="${h + 1}" rx="6.5" fill="none" stroke="rgba(255,255,255,0.52)" stroke-width="0.8"/>
        </g>
      `;
    }

    let innerModules = "";
    if (ctx.shellOnly) {
      // 机械翻页空壳仅保留格间冲压细凹线与 4 枚金属微螺丝（翻页黑窗和通知合体大屏均由 Direct2D 实时精准绘制，便于常驻 4 窗 <-> 通知合体大屏无缝切换！）
      innerModules = "";
    } else if (mode === "compact") {
      innerModules = `
        <g opacity="0.62">
          <line x1="184" y1="34" x2="184" y2="96" stroke="#9EA5AE" stroke-width="0.8"/>
          <line x1="185" y1="34" x2="185" y2="96" stroke="#F6F8FA" stroke-width="0.8"/>
          <line x1="268" y1="34" x2="268" y2="96" stroke="#9EA5AE" stroke-width="0.8"/>
          <line x1="269" y1="34" x2="269" y2="96" stroke="#F6F8FA" stroke-width="0.8"/>
          <line x1="364" y1="34" x2="364" y2="96" stroke="#9EA5AE" stroke-width="0.8"/>
          <line x1="365" y1="34" x2="365" y2="96" stroke="#F6F8FA" stroke-width="0.8"/>
        </g>

        <text x="122" y="40" class="hud-label" font-size="9.5" fill="#5D646D">CPU</text>
        <text x="193" y="40" class="hud-label" font-size="9.5" fill="#5D646D">GPU</text>
        <text x="277" y="40" class="hud-label" font-size="9.5" fill="#5D646D">SSD</text>
        <text x="373" y="40" class="hud-label" font-size="9.5" fill="#5D646D">NET</text>

        ${flipWindow(120, 44, 56, 51, `${t.cpu}%`, "")}
        ${flipWindow(192, 44, 68, 51, `${t.gpu}°`, `<g>${gpuScale.join("")}</g>`)}
        ${flipWindow(276, 44, 80, 51, `${t.ssd}`, "")}

        <g>
          <rect x="372" y="44" width="60" height="23.5" rx="5" fill="url(#${uid}_leafTop)" stroke="#2F3339" stroke-width="0.8"/>
          <text x="402" y="60.5" text-anchor="middle" class="hud-flip-value tnum" font-size="13.5" fill="#88BAED">↑ ${t.netUp}</text>
          <rect x="372" y="71.5" width="60" height="23.5" rx="5" fill="url(#${uid}_leafBot)" stroke="#2F3339" stroke-width="0.8"/>
          <text x="402" y="88" text-anchor="middle" class="hud-flip-value tnum" font-size="13.5" fill="#EEF2F6">↓ ${t.netDown}</text>
        </g>

        <g>
          <rect x="454" y="40" width="60" height="55" rx="8" fill="#141619" stroke="#858C95" stroke-width="1"/>
          <rect x="455" y="41" width="58" height="53" rx="7" fill="url(#${uid}_eqWell)"/>
          ${eqBars}
          <polygon points="457,42 496,42 468,93 457,93" fill="url(#${uid}_glassSheen)"/>
          <rect x="454.5" y="40.5" width="59" height="54" rx="7.5" fill="none" stroke="rgba(255,255,255,0.45)" stroke-width="0.8"/>
        </g>
      `;
    } else {
      innerModules = `
        <g>
          <rect x="118.5" y="34.5" width="319" height="61" rx="8.5" fill="#7D848C" opacity="0.52"/>
          <rect x="120" y="36" width="316" height="58" rx="7" fill="#0B0C0E"/>
          <rect x="121.5" y="37.5" width="313" height="27" rx="5.5" fill="url(#${uid}_leafTop)"/>
          <rect x="121.5" y="65.8" width="313" height="26.2" rx="5.5" fill="url(#${uid}_leafBot)"/>
          <line x1="121.5" y1="65" x2="434.5" y2="65" stroke="rgba(6,7,9,0.85)" stroke-width="1.3"/>
          <rect x="121.5" y="60.5" width="2.6" height="9" rx="1" fill="#636972"/>
          <rect x="431.9" y="60.5" width="2.6" height="9" rx="1" fill="#636972"/>
          <rect x="131" y="44" width="2.8" height="42" rx="1.4" fill="${gem.dot}"/>
          <text x="142" y="57.5" class="hud-cn-title" font-size="13.5" fill="#F2F5F8">${DockDesign.escapeHtml(notify.sender)}</text>
          <text x="198" y="57" class="hud-cn-body" font-size="11" fill="#8C95A2">· ${DockDesign.escapeHtml(notify.app)}</text>
          <text x="142" y="82.5" class="hud-cn-body" font-size="12" fill="#B9C2CE">${DockDesign.escapeHtml(notify.body.slice(0, 20))}…</text>
          <rect x="119.5" y="35.5" width="317" height="59" rx="7.5" fill="none" stroke="rgba(255,255,255,0.48)" stroke-width="0.8"/>
        </g>

        <g class="hud-hit" data-action="view" data-skin="flip_clock">
          <rect x="454" y="38" width="60" height="54" rx="8" fill="#0E1013" stroke="#858C95" stroke-width="1"/>
          <rect x="456.5" y="40.5" width="55" height="49" rx="6" fill="url(#${uid}_keyCap)" stroke="rgba(255,255,255,0.16)" stroke-width="0.9"/>
          <circle cx="484" cy="52" r="2.6" fill="${gem.dot}"/>
          <text x="484" y="74" text-anchor="middle" class="hud-cn-title" font-size="12.5" fill="#F1F4F7">${notify.action}</text>
        </g>
      `;
    }

    return `
      <svg width="568" height="154" viewBox="0 0 568 154" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="机械翻页拉丝铝表灵动岛">
        <defs>
          <filter id="${uid}_shadow" filterUnits="userSpaceOnUse" x="-20" y="-20" width="608" height="194">
            <feDropShadow dx="6" dy="14" stdDeviation="11" flood-color="${isDark ? "#000000" : "#566370"}" flood-opacity="${isDark ? "0.64" : "0.28"}"/>
            <feDropShadow dx="0" dy="3" stdDeviation="2.5" flood-color="${isDark ? "#000000" : "#3B444E"}" flood-opacity="${isDark ? "0.48" : "0.18"}"/>
          </filter>

          <!-- 水平微米拉丝铝噪点滤镜 -->
          <filter id="${uid}_brush">
            <feTurbulence type="fractalNoise" baseFrequency="0.012 0.85" numOctaves="2" seed="7"/>
            <feColorMatrix type="saturate" values="0"/>
          </filter>
          <clipPath id="${uid}_chassisClip">
            <path d="${chassisPath}"/>
          </clipPath>

          <linearGradient id="${uid}_aluBody" x1="0" y1="22" x2="0" y2="122" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#EEF1F4"/>
            <stop offset="18%" stop-color="#E1E5E9"/>
            <stop offset="56%" stop-color="#CFD5DB"/>
            <stop offset="88%" stop-color="#BCC3CA"/>
            <stop offset="100%" stop-color="#AEB6BE"/>
          </linearGradient>

          <linearGradient id="${uid}_bevel" x1="0" y1="22" x2="0" y2="108" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFFFF"/>
            <stop offset="50%" stop-color="#C6CDD4"/>
            <stop offset="100%" stop-color="#8A929B"/>
          </linearGradient>

          <linearGradient id="${uid}_crownRing" x1="42" y1="38" x2="94" y2="92" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#F7F9FB"/>
            <stop offset="48%" stop-color="#C8CFD6"/>
            <stop offset="100%" stop-color="#8B939D"/>
          </linearGradient>

          <radialGradient id="${uid}_gem" cx="44%" cy="38%" r="58%">
            <stop offset="0%" stop-color="${gem.coreLight}"/>
            <stop offset="42%" stop-color="${gem.mid}"/>
            <stop offset="82%" stop-color="${gem.deep}"/>
            <stop offset="100%" stop-color="${gem.rim}"/>
          </radialGradient>

          <linearGradient id="${uid}_leafTop" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="#272A30"/>
            <stop offset="100%" stop-color="#17191D"/>
          </linearGradient>
          <linearGradient id="${uid}_leafBot" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="#1F2227"/>
            <stop offset="100%" stop-color="#121418"/>
          </linearGradient>
          <linearGradient id="${uid}_keyCap" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="#2D3138"/>
            <stop offset="100%" stop-color="#181B1F"/>
          </linearGradient>
          <linearGradient id="${uid}_eqWell" x1="0" y1="41" x2="0" y2="94" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#1B1E23"/>
            <stop offset="100%" stop-color="#0E1013"/>
          </linearGradient>
          <linearGradient id="${uid}_glassSheen" x1="457" y1="42" x2="490" y2="90" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.16"/>
            <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0"/>
          </linearGradient>
          <linearGradient id="${uid}_tungsten" x1="0" y1="50" x2="0" y2="88" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFF2D6"/>
            <stop offset="55%" stop-color="#F2C78E"/>
            <stop offset="100%" stop-color="#BA864C"/>
          </linearGradient>
        </defs>

        <g filter="url(#${uid}_shadow)">
          <path d="${chassisPath}" fill="url(#${uid}_aluBody)" stroke="url(#${uid}_bevel)" stroke-width="1.6"/>
        </g>

        <!-- 极细腻横向 CNC 拉丝肌理层（克制 5.5% 透明度，赋予真实金属微粒质感） -->
        <rect x="20" y="20" width="530" height="106" filter="url(#${uid}_brush)" opacity="0.055" clip-path="url(#${uid}_chassisClip)"/>

        <!-- 跑道型沉雕细凹槽 -->
        <rect x="28.5" y="27.5" width="511" height="75" rx="37.5" fill="none" stroke="rgba(110,118,128,0.48)" stroke-width="1.1"/>
        <rect x="29.5" y="28.5" width="509" height="73" rx="36.5" fill="none" stroke="rgba(255,255,255,0.78)" stroke-width="0.9"/>

        <g class="hud-hit" data-action="expand" data-skin="flip_clock">
          <path d="M 220,108 L 348,108 L 328,121 L 240,121 Z" fill="rgba(255,255,255,0.14)"/>
          <line x1="242" y1="120.5" x2="326" y2="120.5" stroke="rgba(255,255,255,0.65)" stroke-width="0.9"/>
          <path d="M 278.5,112 L 284,117.5 L 289.5,112" fill="none" stroke="#4D545D" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
        </g>

        ${renderMicroScrew(109, 37, 2.7, "steel")}
        ${renderMicroScrew(109, 93, 2.7, "steel")}
        ${renderMicroScrew(442, 37, 2.7, "steel")}
        ${renderMicroScrew(442, 93, 2.7, "steel")}

        <!-- 左端 60 齿滚花刻度表冠与 Leica 级深邃光学宝石凸面镜 -->
        <g>
          <circle cx="68" cy="65" r="32.5" fill="#7D848D" opacity="0.35"/>
          <g>${knurlLines.join("")}</g>
          <circle cx="68" cy="65" r="29.5" fill="url(#${uid}_crownRing)" stroke="rgba(96,104,114,0.55)" stroke-width="0.9"/>
          <g>${bezelTicks.join("")}</g>
          <circle cx="68" cy="65" r="21.5" fill="#2A2D32" stroke="rgba(255,255,255,0.75)" stroke-width="0.9"/>
          <circle cx="68" cy="65" r="18.2" fill="url(#${uid}_gem)"/>
          <path d="M 59,75 A 12.5,12.5 0 0 0 77,75" fill="none" stroke="rgba(255,232,220,0.46)" stroke-width="1.9" stroke-linecap="round"/>
          <path d="M 56,57.5 A 14,14 0 0 1 73,50.5" fill="none" stroke="rgba(255,255,255,0.62)" stroke-width="1.5" stroke-linecap="round"/>
        </g>

        ${innerModules}
      </svg>
    `;
  };

  /**
   * 03 实验室铝 · 阶梯亚克力
   * 精修要点：
   * - 通知正文留足 18px 右侧留白，绝不挨到右冰块「查看」键
   * - 强化 4mm 厚壁亚克力光学折射侧壁与暖橘红通透指示灯芯
   */
  renderers.lab_acrylic = function (ctx) {
    const { mode, env, t, notify } = ctx;
    const gem = DockDesign.getGemPalette(mode);
    const uid = `lab_${ctx.uid}`;
    const isDark = env === "dark" || env === "ide";

    const basePlate = [
      "M 110,27 L 516,27 Q 524,27 524,35 L 524,99 Q 524,107 516,107 L 110,107",
      "Q 104,107 104,101 L 104,95",
      "A 31,31 0 0 0 104,39",
      "L 104,33 Q 104,27 110,27 Z"
    ].join(" ");

    const acrylicTop = [
      "M 146,23 L 282,23 L 298,32 L 508,32",
      "Q 516,32 516,40 L 516,94 Q 516,102 508,102",
      "L 146,102 Q 138,102 138,94 L 138,31 Q 138,23 146,23 Z"
    ].join(" ");

    // 左端实验台标志性暖橘红通透按钮（微信态切翡翠、隐私态切冷银）
    const labLens = mode === "wechat"
      ? { c0: "#7AF0B8", c1: "#1FA162", c2: "#0B4D2D" }
      : mode === "privacy"
        ? { c0: "#F4F7FA", c1: "#9AA5B2", c2: "#505A66" }
        : { c0: "#FF9F5A", c1: "#E44A1E", c2: "#8E1A09" };

    const gpuDots = [];
    for (let i = 0; i < 12; i++) {
      gpuDots.push(`<circle cx="${i * 4.5}" cy="0" r="1.45" fill="${i < 5 ? "#DC6639" : "#D5C6BC"}"/>`);
    }

    const ssdTicks = [];
    for (let i = 0; i < 16; i++) {
      ssdTicks.push(`<rect x="${i * 3.2}" y="0" width="1.4" height="7" rx="0.6" fill="${i < 8 ? "#4A4E55" : "#C5C7CB"}"/>`);
    }

    const eqBars = t.eq.slice(0, 7).map((v, i) => {
      const h = Math.round(10 + v * 22);
      const x = 445 + i * 7.2;
      const y = 84 - h;
      return `
        <rect x="${x.toFixed(1)}" y="50" width="2.6" height="34" rx="1.3" fill="rgba(90,94,100,0.16)"/>
        <rect class="eq-bar" x="${x.toFixed(1)}" y="${y.toFixed(1)}" width="2.6" height="${h}" rx="1.3" fill="#464A51"/>
      `;
    }).join("");

    let content = "";
    let rightChamber = "";
    if (ctx.shellOnly) {
      content = "";
      rightChamber = "";
    } else if (mode === "compact") {
      content = `
        <g transform="translate(158, 46)">
          <text x="0" y="11" class="hud-label" font-size="10.5" fill="#777879">CPU</text>
          <text x="0" y="31" class="hud-value tnum" font-size="16" fill="#18191B">${t.cpu}%</text>
          <rect x="0" y="42" width="46" height="2.4" rx="1.2" fill="#D5D7DA"/>
          <rect x="0" y="42" width="8" height="2.4" rx="1.2" fill="#3B6EE0"/>
        </g>

        <g transform="translate(226, 46)">
          <text x="0" y="11" class="hud-label" font-size="10.5" fill="#777879">GPU</text>
          <text x="0" y="31" class="hud-value tnum" font-size="16" fill="#18191B">${t.gpu}°</text>
          <g transform="translate(1.5, 43)">${gpuDots.join("")}</g>
        </g>

        <g transform="translate(298, 46)">
          <text x="0" y="11" class="hud-label" font-size="10.5" fill="#777879">SSD</text>
          <text x="0" y="31" class="hud-value tnum" font-size="16" fill="#18191B">${t.ssd}</text>
          <g transform="translate(0, 39)">${ssdTicks.join("")}</g>
        </g>

        <g transform="translate(368, 46)">
          <text x="0" y="11" class="hud-label" font-size="10.5" fill="#777879">NET</text>
          <text x="0" y="29" class="hud-value tnum" font-size="13.5" fill="#3667D6">↑ ${t.netUp}</text>
          <text x="0" y="46" class="hud-value tnum" font-size="13.5" fill="#18191B">↓ ${t.netDown}</text>
        </g>
      `;
      rightChamber = eqBars;
    } else {
      content = `
        <g transform="translate(158, 48)">
          <circle cx="4" cy="10" r="3.4" fill="${gem.dot}"/>
          <text x="14" y="14" class="hud-cn-title" font-size="14" fill="#18191B">${DockDesign.escapeHtml(notify.sender)}</text>
          <text x="72" y="13.5" class="hud-cn-body" font-size="11.5" fill="#737578">· ${DockDesign.escapeHtml(notify.app)}</text>
          <text x="0" y="36" class="hud-cn-body" font-size="12" fill="#46484C">${DockDesign.escapeHtml(notify.body.slice(0, 17))}…</text>
        </g>
      `;
      rightChamber = `
        <g class="hud-hit" data-action="view" data-skin="lab_acrylic">
          <rect x="438" y="45" width="60" height="44" rx="7" fill="rgba(255,255,255,0.72)" stroke="rgba(120,122,126,0.28)" stroke-width="1"/>
          <circle cx="487" cy="54" r="2.6" fill="${gem.dot}"/>
          <text x="468" y="72.5" text-anchor="middle" class="hud-cn-title" font-size="12.5" fill="${gem.accentText}">${notify.action}</text>
        </g>
      `;
    }

    return `
      <svg width="560" height="154" viewBox="0 0 560 154" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="实验室铝阶梯亚克力灵动岛">
        <defs>
          <filter id="${uid}_shadow" filterUnits="userSpaceOnUse" x="-20" y="-20" width="600" height="194">
            <feDropShadow dx="7" dy="14" stdDeviation="11" flood-color="${isDark ? "#000000" : "#5B554C"}" flood-opacity="${isDark ? "0.62" : "0.26"}"/>
            <feDropShadow dx="1" dy="3" stdDeviation="2.2" flood-color="${isDark ? "#000000" : "#3E3A34"}" flood-opacity="${isDark ? "0.46" : "0.16"}"/>
          </filter>
          <filter id="${uid}_plateShadow" x="-10%" y="-18%" width="122%" height="145%">
            <feDropShadow dx="0" dy="4.5" stdDeviation="3.8" flood-color="#55524C" flood-opacity="0.20"/>
          </filter>

          <linearGradient id="${uid}_aluBase" x1="104" y1="27" x2="104" y2="107" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#ECEAE5"/>
            <stop offset="50%" stop-color="#DCDBD6"/>
            <stop offset="100%" stop-color="#C6C4BE"/>
          </linearGradient>

          <linearGradient id="${uid}_acrylic" x1="0" y1="23" x2="0" y2="102" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.93"/>
            <stop offset="48%" stop-color="#F5F5F3" stop-opacity="0.80"/>
            <stop offset="100%" stop-color="#E7E6E2" stop-opacity="0.88"/>
          </linearGradient>

          <linearGradient id="${uid}_ring" x1="56" y1="44" x2="100" y2="90" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#F7F6F2"/>
            <stop offset="48%" stop-color="#D0CECA"/>
            <stop offset="100%" stop-color="#9A9790"/>
          </linearGradient>

          <radialGradient id="${uid}_lens" cx="44%" cy="40%" r="58%">
            <stop offset="0%" stop-color="${labLens.c0}"/>
            <stop offset="56%" stop-color="${labLens.c1}"/>
            <stop offset="100%" stop-color="${labLens.c2}"/>
          </radialGradient>
        </defs>

        <g class="hud-hit" data-action="expand" data-skin="lab_acrylic" filter="url(#${uid}_shadow)">
          <rect x="451" y="102" width="38" height="19" rx="5" fill="url(#${uid}_aluBase)" stroke="rgba(128,124,118,0.52)" stroke-width="1"/>
          <line x1="454" y1="119.5" x2="486" y2="119.5" stroke="rgba(255,255,255,0.65)" stroke-width="0.9"/>
          <path d="M 465.5,110.5 L 470,115 L 474.5,110.5" fill="none" stroke="#4F5052" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
        </g>

        <g filter="url(#${uid}_shadow)">
          <path d="${basePlate}" fill="url(#${uid}_aluBase)" stroke="rgba(140,136,128,0.52)" stroke-width="1.2"/>
          <path d="${basePlate}" fill="none" stroke="rgba(255,255,255,0.75)" stroke-width="0.9" transform="translate(0,0.8) scale(0.996 0.98)" style="transform-origin:314px 67px;"/>
        </g>

        <circle cx="445" cy="30" r="1.4" fill="#8C8983"/>
        <circle cx="445" cy="104" r="1.4" fill="#8C8983"/>
        <circle cx="514" cy="30" r="1.4" fill="#8C8983"/>

        <g filter="url(#${uid}_shadow)">
          <circle cx="78" cy="67" r="24.5" fill="url(#${uid}_ring)" stroke="rgba(130,126,120,0.55)" stroke-width="1"/>
          <circle cx="78" cy="67" r="23" fill="none" stroke="rgba(255,255,255,0.82)" stroke-width="0.95"/>
          <circle cx="78" cy="67" r="16.8" fill="#3B1A10"/>
          <circle cx="78" cy="67" r="15.2" fill="url(#${uid}_lens)"/>
          <path d="M 71,74.5 A 10,10 0 0 0 85,74.5" fill="none" stroke="rgba(255,238,214,0.58)" stroke-width="1.7" stroke-linecap="round"/>
          <path d="M 68,61 A 11.5,11.5 0 0 1 81,55" fill="none" stroke="rgba(255,255,255,0.68)" stroke-width="1.4" stroke-linecap="round"/>
        </g>

        <!-- 上层阶梯斜切 4mm 厚壁光学亚克力盖板 -->
        <g filter="url(#${uid}_plateShadow)">
          <!-- 亚克力外厚壁折射框 -->
          <path d="${acrylicTop}" fill="url(#${uid}_acrylic)" stroke="rgba(148,145,140,0.56)" stroke-width="1.2"/>
          <path d="${acrylicTop}" fill="none" stroke="rgba(255,255,255,0.98)" stroke-width="2.2" transform="scale(0.988 0.935)" style="transform-origin:327px 62px;"/>
          <path d="${acrylicTop}" fill="none" stroke="rgba(160,158,152,0.34)" stroke-width="0.9" transform="scale(0.98 0.90)" style="transform-origin:327px 62px;"/>
          <path d="M 146,24.5 L 281,24.5 L 297,33.5 L 508,33.5" fill="none" stroke="#FFFFFF" stroke-width="1.6" opacity="0.96"/>
        </g>

        <g>
          <rect x="434" y="41" width="68" height="52" rx="9" fill="#DEDDDA" opacity="0.58"/>
          <rect x="435.5" y="42.5" width="65" height="49" rx="8" fill="#EFEFED" stroke="rgba(255,255,255,0.92)" stroke-width="1.2"/>
          <rect x="435.5" y="42.5" width="65" height="49" rx="8" fill="none" stroke="rgba(140,138,132,0.34)" stroke-width="0.9"/>
        </g>

        ${content}
        ${rightChamber}
      </svg>
    `;
  };

  /**
   * 06 黑钛机甲 · 熔岩琥珀
   * 精修要点：
   * - 匀称拉宽 228K 与 NET 之间的间距，彻底不挤
   * - 增强顶部/左右黑钛装甲削斜面明暗转折与立体感
   * - 通知态右侧「查看」按键采用与装甲尾舱一致的斜切几何形态
   */
  renderers.mecha_amber = function (ctx) {
    const { mode, env, t, notify } = ctx;
    const gem = DockDesign.getGemPalette(mode);
    const uid = `mca_${ctx.uid}`;
    const isDark = env === "dark" || env === "ide";

    const armorOuter = "M 22,68 L 54,44 L 116,28 L 464,28 L 526,44 L 558,68 L 526,92 L 464,108 L 116,108 L 54,92 Z";
    const topBevelFacet = "M 22,68 L 54,44 L 116,28 L 464,28 L 526,44 L 558,68 L 522,52 L 460,36 L 120,36 L 58,52 Z";
    const centerGlass = "M 132,37 L 448,37 L 460,48 L 460,88 L 448,99 L 132,99 L 120,88 L 120,48 Z";
    const leftPod = "M 64,51 L 106,42 L 112,50 L 112,86 L 106,94 L 64,85 Z";
    const rightPod = "M 474,42 L 526,53 L 542,68 L 526,83 L 474,94 L 468,86 L 468,50 Z";

    const cpuLeds = [];
    for (let i = 0; i < 15; i++) {
      const x = i * 4.2;
      const active = i < 4;
      cpuLeds.push(`<rect x="${x.toFixed(1)}" y="0" width="2.4" height="5" rx="0.6" fill="${active ? "#F4AD5E" : "#4A3B2B"}" opacity="${active ? "0.95" : "0.55"}"/>`);
    }

    const gpuArcTicks = [];
    for (let i = 0; i <= 14; i++) {
      const deg = -142 + i * 7.4;
      const rad = (deg * Math.PI) / 180;
      const cx = 30;
      const cy = 44;
      const r1 = 36;
      const r2 = i % 7 === 0 ? 30.5 : 32.8;
      const x1 = cx + Math.cos(rad) * r1;
      const y1 = cy + Math.sin(rad) * r1;
      const x2 = cx + Math.cos(rad) * r2;
      const y2 = cy + Math.sin(rad) * r2;
      gpuArcTicks.push(`<line x1="${x1.toFixed(1)}" y1="${y1.toFixed(1)}" x2="${x2.toFixed(1)}" y2="${y2.toFixed(1)}" stroke="${i <= 7 ? "#F2A858" : "#6D5B47"}" stroke-width="${i % 7 === 0 ? "1.1" : "0.75"}"/>`);
    }

    const ssdMatrix = [];
    const cols = [3, 3, 2, 1, 2, 3, 2, 1, 1, 2, 1, 1, 1, 1];
    cols.forEach((lv, c) => {
      for (let r = 0; r < 3; r++) {
        const lit = 3 - r <= lv && c < 8;
        ssdMatrix.push(`<rect x="${c * 4.1}" y="${r * 3.4}" width="2.3" height="2.2" rx="0.4" fill="${lit ? "#F0A85B" : "#453A2F"}" opacity="${lit ? "0.92" : "0.45"}"/>`);
      }
    });

    const eqBars = t.eq.slice(0, 6).map((v, i) => {
      const h = Math.round(9 + v * 17);
      const x = 476 + i * 5.4;
      const y = 68 - h / 2;
      return `<rect class="eq-bar" x="${x.toFixed(1)}" y="${y.toFixed(1)}" width="2.6" height="${h}" rx="1.1" fill="url(#${uid}_amberLed)"/>`;
    }).join("");

    const slitColor = mode === "wechat" ? "#3AD086" : mode === "privacy" ? "#B8C4D4" : "#E59A4B";

    let screenContent = "";
    let rightPodContent = "";
    if (ctx.shellOnly) {
      screenContent = "";
      rightPodContent = "";
    } else if (mode === "compact") {
      screenContent = `
        <g transform="translate(136, 48)">
          <text x="0" y="13" class="hud-label" font-size="10" fill="#8C9099">CPU</text>
          <text x="28" y="13" class="hud-value tnum" font-size="15" fill="#F3F5F7">${t.cpu}%</text>
          <g transform="translate(0, 29)">${cpuLeds.join("")}</g>
        </g>

        <g transform="translate(212, 48)">
          <text x="0" y="13" class="hud-label" font-size="10" fill="#8C9099">GPU</text>
          <text x="28" y="13" class="hud-value tnum" font-size="15" fill="#F3F5F7">${t.gpu}°</text>
          <g transform="translate(0, 24)">
            <path d="M 4,14 Q 30,4 56,14" fill="none" stroke="#E89D4C" stroke-width="1.3" opacity="0.82"/>
            ${gpuArcTicks.join("")}
            <line x1="30" y1="6" x2="30" y2="14" stroke="#FFE3BA" stroke-width="1.5" stroke-linecap="round"/>
          </g>
        </g>

        <g transform="translate(288, 48)">
          <text x="0" y="13" class="hud-label" font-size="10" fill="#8C9099">SSD</text>
          <text x="26" y="13" class="hud-value tnum" font-size="15" fill="#F3F5F7">${t.ssd}</text>
          <g transform="translate(0, 25)">${ssdMatrix.join("")}</g>
        </g>

        <g transform="translate(376, 48)">
          <text x="0" y="13" class="hud-label" font-size="10" fill="#8C9099">NET</text>
          <text x="26" y="13" class="hud-value tnum" font-size="13.5" fill="#F5B263">↑ ${t.netUp}</text>
          <text x="22" y="34" class="hud-value tnum" font-size="13.5" fill="#ECEFF4">↓ ${t.netDown}</text>
        </g>
      `;

      rightPodContent = `
        ${eqBars}
        <g class="hud-hit" data-action="expand" data-skin="mecha_amber">
          <rect x="510" y="54" width="24" height="28" fill="transparent"/>
          <path d="M 516,65 L 521,70.5 L 526,65" fill="none" stroke="#E5B075" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
        </g>
      `;
    } else {
      screenContent = `
        <g transform="translate(142, 48)">
          <rect x="0" y="3" width="2.8" height="35" rx="1.4" fill="${gem.dot}"/>
          <text x="12" y="15" class="hud-cn-title" font-size="14" fill="#F3F5F8">${DockDesign.escapeHtml(notify.sender)}</text>
          <text x="68" y="14.5" class="hud-cn-body" font-size="11" fill="#8C929D">· ${DockDesign.escapeHtml(notify.app)}</text>
          <text x="12" y="35" class="hud-cn-body" font-size="12" fill="#B6BDC8">${DockDesign.escapeHtml(notify.body.slice(0, 19))}…</text>
        </g>
      `;

      // 与右斜切尾舱贴合的多边形装甲战术「查看」按压微键
      rightPodContent = `
        <g class="hud-hit" data-action="view" data-skin="mecha_amber">
          <path d="M 476,48 L 522,57 L 532,68 L 522,79 L 476,88 L 472,82 L 472,54 Z" fill="url(#${uid}_tacBtn)" stroke="rgba(255,255,255,0.18)" stroke-width="0.9"/>
          <text x="499" y="72.5" text-anchor="middle" class="hud-cn-title" font-size="12" fill="${gem.accentDarkBg}">${notify.action}</text>
        </g>
      `;
    }

    return `
      <svg width="580" height="142" viewBox="0 0 580 142" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="黑钛机甲熔岩琥珀灵动岛">
        <defs>
          <filter id="${uid}_shadow" filterUnits="userSpaceOnUse" x="-20" y="-20" width="620" height="182">
            <feDropShadow dx="0" dy="12" stdDeviation="11" flood-color="#000000" flood-opacity="${isDark ? "0.75" : "0.42"}"/>
            <feDropShadow dx="0" dy="3" stdDeviation="2.5" flood-color="#000000" flood-opacity="0.45"/>
          </filter>
          <filter id="${uid}_slitBlur" x="-20%" y="-120%" width="140%" height="340%">
            <feGaussianBlur stdDeviation="4.5"/>
          </filter>

          <linearGradient id="${uid}_titanium" x1="0" y1="28" x2="0" y2="108" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#444852"/>
            <stop offset="18%" stop-color="#282B32"/>
            <stop offset="52%" stop-color="#1D1F25"/>
            <stop offset="86%" stop-color="#14161A"/>
            <stop offset="100%" stop-color="#292C34"/>
          </linearGradient>

          <linearGradient id="${uid}_topFacet" x1="0" y1="28" x2="0" y2="68" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.14"/>
            <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0.0"/>
          </linearGradient>

          <linearGradient id="${uid}_edgeHi" x1="22" y1="28" x2="558" y2="108" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#7A808E"/>
            <stop offset="50%" stop-color="#505662"/>
            <stop offset="100%" stop-color="#262930"/>
          </linearGradient>

          <linearGradient id="${uid}_screen" x1="0" y1="37" x2="0" y2="99" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#14161A"/>
            <stop offset="48%" stop-color="#0A0B0E"/>
            <stop offset="100%" stop-color="#101216"/>
          </linearGradient>
          <linearGradient id="${uid}_tacBtn" x1="0" y1="48" x2="0" y2="88" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#2E323A"/>
            <stop offset="100%" stop-color="#1A1D22"/>
          </linearGradient>
          <linearGradient id="${uid}_sheen" x1="210" y1="37" x2="290" y2="99" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.09"/>
            <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0"/>
          </linearGradient>

          <radialGradient id="${uid}_lens" cx="42%" cy="38%" r="58%">
            <stop offset="0%" stop-color="${gem.coreLight}"/>
            <stop offset="45%" stop-color="${gem.mid}"/>
            <stop offset="86%" stop-color="${gem.deep}"/>
            <stop offset="100%" stop-color="${gem.rim}"/>
          </radialGradient>

          <linearGradient id="${uid}_amberLed" x1="0" y1="54" x2="0" y2="82" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFE0AE"/>
            <stop offset="55%" stop-color="#E89D4C"/>
            <stop offset="100%" stop-color="#9A5B22"/>
          </linearGradient>
        </defs>

        <g opacity="${isDark ? "0.78" : "0.42"}">
          <rect x="148" y="25.5" width="284" height="3" rx="1.5" fill="${slitColor}" filter="url(#${uid}_slitBlur)"/>
          <rect x="148" y="107.5" width="284" height="3" rx="1.5" fill="${slitColor}" filter="url(#${uid}_slitBlur)"/>
          <line x1="168" y1="27.5" x2="412" y2="27.5" stroke="#FFF0D6" stroke-width="1" opacity="0.65"/>
          <line x1="168" y1="108.5" x2="412" y2="108.5" stroke="#FFF0D6" stroke-width="1" opacity="0.5"/>
        </g>

        <g filter="url(#${uid}_shadow)">
          <path d="${armorOuter}" fill="url(#${uid}_titanium)" stroke="url(#${uid}_edgeHi)" stroke-width="1.3"/>
          <!-- 顶部削切受光斜装甲面 -->
          <path d="${topBevelFacet}" fill="url(#${uid}_topFacet)"/>
          <path d="M 22,68 L 58,68 M 522,68 L 558,68" stroke="rgba(255,255,255,0.14)" stroke-width="1"/>
          <path d="M 54,44 L 64,51 M 54,92 L 64,85 M 526,44 L 518,52 M 526,92 L 518,84" stroke="rgba(255,255,255,0.16)" stroke-width="0.95"/>
        </g>

        ${renderMicroScrew(118, 39, 2.5, "copper")}
        ${renderMicroScrew(118, 97, 2.5, "copper")}
        ${renderMicroScrew(290, 32.5, 2.1, "copper")}
        ${renderMicroScrew(290, 103.5, 2.1, "copper")}
        ${renderMicroScrew(462, 39, 2.5, "copper")}
        ${renderMicroScrew(462, 97, 2.5, "copper")}

        <g>
          <path d="${leftPod}" fill="#14161A" stroke="rgba(255,255,255,0.12)" stroke-width="0.9"/>
          <circle cx="91" cy="68" r="16.5" fill="#23262D" stroke="rgba(255,255,255,0.16)" stroke-width="0.8"/>
          <circle cx="91" cy="68" r="12.5" fill="#0B0C0E"/>
          <circle cx="91" cy="68" r="10.8" fill="url(#${uid}_lens)"/>
          <path d="M 85,73.5 A 8,8 0 0 0 97,73.5" fill="none" stroke="rgba(255,220,198,0.48)" stroke-width="1.35" stroke-linecap="round"/>
          <path d="M 84,63 A 9,9 0 0 1 94,59" fill="none" stroke="rgba(255,255,255,0.68)" stroke-width="1.3" stroke-linecap="round"/>
        </g>

        <g>
          <path d="${centerGlass}" fill="url(#${uid}_screen)" stroke="rgba(255,255,255,0.13)" stroke-width="1"/>
          <polygon points="184,38 272,38 228,98 140,98" fill="url(#${uid}_sheen)"/>
        </g>

        <path d="${rightPod}" fill="#121418" stroke="rgba(255,255,255,0.12)" stroke-width="0.9"/>

        ${screenContent}
        ${rightPodContent}
      </svg>
    `;
  };
})(window);
