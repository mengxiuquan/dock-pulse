/* ==========================================================================
   玻璃 / 光学 / 白瓷流派高精 SVG 物理建模组件（v2 精修定稿版）
   包含：01 琥珀液滴吹制玻璃、04 光学液玻钛白镜圈、05 白瓷机甲冰晶分体、07 新月冰弧悬浮玻璃
   ========================================================================== */
(function (global) {
  const DockDesign = (global.DockDesign = global.DockDesign || {});
  const renderers = (DockDesign.renderers = DockDesign.renderers || {});

  /**
   * 01 琥珀液滴 · 吹制玻璃
   * 精修要点：
   * - 4 组数据重新匀称排布，NET 完整居中于右峰宽腹，彻底不碰收腰玻璃壁
   * - 强化吹制厚玻璃双肩弯曲镜面灯带、深焦糖厚壁折光棱与真实日光焦散射线
   * - 左水晶球内悬浮温润磨砂次表面珊瑚红/翡翠玉珠，消除僵硬黑边
   */
  renderers.amber_drop = function (ctx) {
    const { mode, env, t, notify } = ctx;
    const gem = DockDesign.getGemPalette(mode);
    const uid = `amb_${ctx.uid}`;
    const isDark = env === "dark" || env === "ide";

    // 有机吹制双峰花生 + 纤颈 + 尾泡闭环路径
    const bodyPath = [
      "M 116,74",
      "C 116,40 144,22 184,24",
      "C 216,26 238,42 268,42",
      "C 298,42 320,24 358,24",
      "C 394,24 414,46 428,57",
      "C 436,63 446,61 454,52",
      "C 465,40 482,37 498,44",
      "C 516,51 524,62 524,74",
      "C 524,86 516,97 498,104",
      "C 482,111 465,108 454,96",
      "C 446,87 436,85 428,91",
      "C 414,102 394,124 358,124",
      "C 320,124 298,106 268,106",
      "C 238,106 216,122 184,124",
      "C 144,126 116,108 116,74 Z"
    ].join(" ");

    // 左峰与右峰厚玻璃肩部饱满弯曲镜面高光月牙（吹制琉璃核心质感）
    const leftShoulderHi = "M 134,54 C 144,33 170,27 198,32 C 180,34 156,42 140,60 Z";
    const rightShoulderHi = "M 326,38 C 344,27 374,27 398,42 C 378,36 352,36 326,38 Z";
    const topFlowHi = [
      "M 132,58",
      "C 142,35 168,28 194,30",
      "C 220,32 242,46 268,46",
      "C 294,46 318,30 356,30",
      "C 386,30 404,45 416,58",
      "C 400,48 380,39 354,39",
      "C 318,39 294,53 268,53",
      "C 242,53 218,39 192,39",
      "C 166,39 146,47 132,58 Z"
    ].join(" ");

    // 底部厚壁二次反射琥珀亮边
    const botReflectPath = [
      "M 140,104",
      "C 158,119 184,120 208,115",
      "C 234,110 248,100 268,100",
      "C 288,100 308,114 350,117",
      "C 378,119 398,108 410,94",
      "C 394,104 374,111 350,110",
      "C 312,108 290,94 268,94",
      "C 246,94 228,105 202,109",
      "C 176,112 156,110 140,104 Z"
    ].join(" ");

    const bodyFillOpacity = ctx.shellOnly ? 0.74 : (isDark ? 0.88 : 0.36);
    const textMain = "#2B1C10";
    const textMuted = "#7A5D44";

    // 珊瑚陶红 / 翡翠玉石 / 月光珍珠（柔润半透次表面色阶）
    const orbInner = mode === "wechat"
      ? { hi: "#8CF0BC", mid: "#28AD6C", edge: "#13683E", glow: "rgba(56, 204, 128, 0.42)" }
      : mode === "privacy"
        ? { hi: "#F7FAFC", mid: "#B0BAC6", edge: "#727E8C", glow: "rgba(184, 198, 212, 0.38)" }
        : { hi: "#F58A64", mid: "#D85734", edge: "#9B2C16", glow: "rgba(226, 102, 62, 0.38)" };

    const eqBars = t.eq.slice(0, 6).map((v, i) => {
      const h = Math.round(9 + v * 17);
      const x = 460 + i * 5.2;
      const y = 74 - h / 2;
      return `<rect class="eq-bar" x="${x.toFixed(1)}" y="${y.toFixed(1)}" width="2.4" height="${h}" rx="1.2" fill="url(#${uid}_eq)"/>`;
    }).join("");

    let innerContent = "";
    if (ctx.shellOnly) {
      innerContent = "";
    } else if (mode === "compact") {
      innerContent = `
        <!-- 4 组数据完整居于双峰宽腹安全区内，彻底避开右颈收腰线 -->
        <g transform="translate(139, 58)">
          <text x="0" y="14" class="hud-label" font-size="11" fill="${textMuted}">CPU</text>
          <text x="27" y="14" class="hud-value tnum" font-size="14.5" fill="${textMain}">${t.cpu}%</text>
          <path d="M 1,24 Q 23,32.5 47,24" fill="none" stroke="rgba(138, 92, 54, 0.34)" stroke-width="1.4" stroke-linecap="round"/>
          <path d="M 1,24 Q 9,27.5 16,28.5" fill="none" stroke="#CC6E33" stroke-width="1.6" stroke-linecap="round"/>
          <circle cx="3" cy="24.5" r="2.2" fill="#B95824"/>
        </g>

        <g transform="translate(206, 58)">
          <text x="0" y="14" class="hud-label" font-size="11" fill="${textMuted}">GPU</text>
          <text x="27" y="14" class="hud-value tnum" font-size="14.5" fill="${textMain}">${t.gpu}°</text>
          <path d="M 1,30 C 10,30 14,22 21,23 C 28,24 32,29 39,24 C 44,20 48,19 54,21 L 54,31 L 1,31 Z" fill="url(#${uid}_gpuArea)"/>
          <path d="M 1,30 C 10,30 14,22 21,23 C 28,24 32,29 39,24 C 44,20 48,19 54,21" fill="none" stroke="#D97430" stroke-width="1.6" stroke-linecap="round"/>
        </g>

        <g transform="translate(277, 58)">
          <text x="0" y="14" class="hud-label" font-size="11" fill="${textMuted}">SSD</text>
          <text x="26" y="14" class="hud-value tnum" font-size="14.5" fill="${textMain}">${t.ssd}</text>
          <g fill="#A6744C">
            <circle cx="3" cy="27" r="1.0" opacity="0.55"/>
            <circle cx="10.5" cy="25.5" r="1.2" opacity="0.72"/>
            <circle cx="18" cy="28" r="0.9" opacity="0.52"/>
            <circle cx="25.5" cy="24.5" r="1.5" opacity="0.9"/>
            <circle cx="33" cy="26.8" r="1.1" opacity="0.7"/>
            <circle cx="40.5" cy="29" r="1.0" opacity="0.5"/>
            <circle cx="48" cy="25.2" r="1.3" opacity="0.8"/>
            <circle cx="55.5" cy="27.4" r="1.0" opacity="0.54"/>
          </g>
        </g>

        <g transform="translate(350, 56)">
          <text x="0" y="19" class="hud-label" font-size="10.5" fill="${textMuted}">NET</text>
          <text x="25" y="10" class="hud-value tnum" font-size="13.5" fill="#C45C1C">↑ ${t.netUp}</text>
          <text x="25" y="27" class="hud-value tnum" font-size="13.5" fill="${textMain}">↓ ${t.netDown}</text>
        </g>

        <g>
          ${eqBars}
          <g class="hud-hit" data-action="expand" data-skin="amber_drop">
            <rect x="496" y="58" width="22" height="32" fill="transparent"/>
            <path d="M 502,71 L 507.5,76.5 L 513,71" fill="none" stroke="#5F4028" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
          </g>
        </g>
      `;
    } else {
      innerContent = `
        <g transform="translate(144, 52)">
          <circle cx="4" cy="10" r="3.4" fill="${gem.dot}"/>
          <text x="14" y="14" class="hud-cn-title" font-size="13.5" fill="${textMain}">${DockDesign.escapeHtml(notify.sender)}</text>
          <text x="72" y="13.5" class="hud-cn-body" font-size="11" fill="${textMuted}">· ${DockDesign.escapeHtml(notify.app)}</text>
          <text x="0" y="34" class="hud-cn-body" font-size="12" fill="#4E3826">${DockDesign.escapeHtml(notify.body.slice(0, 18))}…</text>
        </g>

        <g class="hud-hit" data-action="view" data-skin="amber_drop">
          <circle cx="485" cy="74" r="21" fill="rgba(255,255,255,0.44)" stroke="rgba(122,90,60,0.3)" stroke-width="1"/>
          <circle cx="485" cy="74" r="19.5" fill="none" stroke="rgba(255,255,255,0.82)" stroke-width="0.95"/>
          <text x="485" y="78.5" text-anchor="middle" class="hud-cn-title" font-size="12" fill="${gem.accentText}">${notify.action}</text>
        </g>
      `;
    }

    return `
      <svg width="564" height="162" viewBox="0 0 564 162" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="琥珀液滴吹制玻璃灵动岛">
        <defs>
          <filter id="${uid}_shadow" filterUnits="userSpaceOnUse" x="-20" y="-20" width="604" height="202">
            <feDropShadow dx="10" dy="16" stdDeviation="11" flood-color="${isDark ? "#000000" : "#6B523B"}" flood-opacity="${isDark ? "0.62" : "0.24"}"/>
            <feDropShadow dx="2" dy="4" stdDeviation="3" flood-color="${isDark ? "#000000" : "#4E3722"}" flood-opacity="${isDark ? "0.45" : "0.15"}"/>
          </filter>
          <filter id="${uid}_causticBlur" x="-40%" y="-40%" width="180%" height="180%">
            <feGaussianBlur stdDeviation="4.8"/>
          </filter>
          <filter id="${uid}_softBlur" x="-30%" y="-30%" width="160%" height="160%">
            <feGaussianBlur stdDeviation="2.2"/>
          </filter>
          <filter id="${uid}_orbSoft" x="-40%" y="-40%" width="180%" height="180%">
            <feGaussianBlur stdDeviation="3.0"/>
          </filter>

          <linearGradient id="${uid}_glassBody" x1="0" y1="22" x2="0" y2="128" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFDF9" stop-opacity="${Math.min(0.92, bodyFillOpacity + 0.2)}"/>
            <stop offset="30%" stop-color="#F6E9D6" stop-opacity="${bodyFillOpacity}"/>
            <stop offset="70%" stop-color="#EAD4B8" stop-opacity="${Math.min(0.88, bodyFillOpacity + 0.12)}"/>
            <stop offset="100%" stop-color="#D9BA94" stop-opacity="${Math.min(0.92, bodyFillOpacity + 0.24)}"/>
          </linearGradient>

          <!-- 厚壁焦糖全内反射暗棱 -->
          <linearGradient id="${uid}_tirOuter" x1="116" y1="24" x2="524" y2="124" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#87613F" stop-opacity="0.78"/>
            <stop offset="32%" stop-color="#583B22" stop-opacity="0.88"/>
            <stop offset="68%" stop-color="#966E4B" stop-opacity="0.76"/>
            <stop offset="100%" stop-color="#68472C" stop-opacity="0.88"/>
          </linearGradient>

          <linearGradient id="${uid}_tirInner" x1="0" y1="24" x2="0" y2="124" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.98"/>
            <stop offset="44%" stop-color="#FFF7EA" stop-opacity="0.45"/>
            <stop offset="80%" stop-color="#FFEBD2" stop-opacity="0.38"/>
            <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0.92"/>
          </linearGradient>

          <linearGradient id="${uid}_topBand" x1="0" y1="28" x2="0" y2="60" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.92"/>
            <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0.0"/>
          </linearGradient>

          <radialGradient id="${uid}_orbShell" cx="38%" cy="32%" r="64%">
            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="${isDark ? "0.78" : "0.46"}"/>
            <stop offset="56%" stop-color="#F2E4D1" stop-opacity="${isDark ? "0.60" : "0.20"}"/>
            <stop offset="84%" stop-color="#B8926D" stop-opacity="0.44"/>
            <stop offset="100%" stop-color="#6B4B30" stop-opacity="0.74"/>
          </radialGradient>

          <radialGradient id="${uid}_orbCore" cx="42%" cy="36%" r="60%">
            <stop offset="0%" stop-color="${orbInner.hi}"/>
            <stop offset="58%" stop-color="${orbInner.mid}"/>
            <stop offset="100%" stop-color="${orbInner.edge}"/>
          </radialGradient>

          <radialGradient id="${uid}_causticGold" cx="50%" cy="50%" r="50%">
            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="1"/>
            <stop offset="38%" stop-color="#FBE6C9" stop-opacity="0.62"/>
            <stop offset="100%" stop-color="#E0B682" stop-opacity="0"/>
          </radialGradient>

          <linearGradient id="${uid}_gpuArea" x1="0" y1="19" x2="0" y2="31" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#E88438" stop-opacity="0.32"/>
            <stop offset="100%" stop-color="#E88438" stop-opacity="0.0"/>
          </linearGradient>
          <linearGradient id="${uid}_eq" x1="0" y1="60" x2="0" y2="88" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#C98A54"/>
            <stop offset="100%" stop-color="#7B4922"/>
          </linearGradient>
        </defs>

        <!-- 第 1 层：吹制厚玻璃日光焦散光斑与交叉折光丝（参考图标志性灵魂光影） -->
        <g opacity="${isDark ? "0.20" : "0.96"}">
          <ellipse cx="76" cy="112" rx="22" ry="9" fill="url(#${uid}_causticGold)" filter="url(#${uid}_causticBlur)"/>
          <ellipse cx="198" cy="134" rx="54" ry="14" fill="url(#${uid}_causticGold)" filter="url(#${uid}_causticBlur)"/>
          <ellipse cx="364" cy="134" rx="56" ry="14" fill="url(#${uid}_causticGold)" filter="url(#${uid}_causticBlur)"/>
          <ellipse cx="490" cy="115" rx="30" ry="10" fill="url(#${uid}_causticGold)" filter="url(#${uid}_causticBlur)"/>
          <!-- 真实焦散交叉光扇 -->
          <path d="M 176,125 L 222,140 M 216,122 L 182,141" stroke="#FFFFFF" stroke-width="2.2" stroke-linecap="round" opacity="0.88" filter="url(#${uid}_softBlur)"/>
          <path d="M 340,125 L 388,140 M 384,122 L 348,141" stroke="#FFFFFF" stroke-width="2.2" stroke-linecap="round" opacity="0.88" filter="url(#${uid}_softBlur)"/>
          <circle cx="198" cy="131" r="4.5" fill="#FFFFFF" opacity="0.92" filter="url(#${uid}_softBlur)"/>
          <circle cx="364" cy="131" r="4.5" fill="#FFFFFF" opacity="0.92" filter="url(#${uid}_softBlur)"/>
        </g>

        <!-- 第 2 层：左独立水晶球 + 温润磨砂次表面悬浮核心 -->
        <g filter="url(#${uid}_shadow)">
          <circle cx="64" cy="74" r="27" fill="url(#${uid}_orbShell)"/>
          <circle cx="65" cy="77" r="14.5" fill="${orbInner.glow}" filter="url(#${uid}_orbSoft)"/>
          <circle cx="64" cy="74" r="11.8" fill="url(#${uid}_orbCore)"/>
          <!-- 珠底微柔次表面聚光 -->
          <path d="M 57,80 A 8.5,8.5 0 0 0 71,80" fill="none" stroke="rgba(255,244,232,0.58)" stroke-width="1.6" stroke-linecap="round"/>
          <!-- 外水晶球厚壁双棱 -->
          <circle cx="64" cy="74" r="26" fill="none" stroke="url(#${uid}_tirOuter)" stroke-width="2.2"/>
          <circle cx="64" cy="74" r="23.4" fill="none" stroke="url(#${uid}_tirInner)" stroke-width="1.7"/>
          <path d="M 45,62 A 21,21 0 0 1 66,49.5" fill="none" stroke="rgba(255,255,255,0.95)" stroke-width="2.8" stroke-linecap="round" filter="url(#${uid}_softBlur)"/>
        </g>

        <!-- 第 3 层：吹制厚玻璃机身 -->
        <g filter="url(#${uid}_shadow)">
          <path d="${bodyPath}" fill="url(#${uid}_glassBody)"/>
          <path d="${bodyPath}" fill="none" stroke="url(#${uid}_tirOuter)" stroke-width="3.2"/>
        </g>

        <!-- 玻璃内折光棱与流动柔光箱曲面高光 -->
        <g>
          <path d="${bodyPath}" fill="none" stroke="rgba(96,64,38,0.28)" stroke-width="6.5" transform="scale(0.992 0.968)" style="transform-origin:320px 74px;" filter="url(#${uid}_softBlur)"/>
          <path d="${bodyPath}" fill="none" stroke="url(#${uid}_tirInner)" stroke-width="2.1" transform="translate(0, 0.5) scale(0.99 0.956)" style="transform-origin: 320px 74px;"/>
          <path d="${topFlowHi}" fill="url(#${uid}_topBand)" filter="url(#${uid}_softBlur)"/>
          <path d="${leftShoulderHi}" fill="rgba(255,255,255,0.92)" filter="url(#${uid}_softBlur)"/>
          <path d="${rightShoulderHi}" fill="rgba(255,255,255,0.88)" filter="url(#${uid}_softBlur)"/>
          <path d="M 466,52 C 478,43 498,44 509,56 C 495,50 478,49 466,52 Z" fill="rgba(255,255,255,0.86)" filter="url(#${uid}_softBlur)"/>
          <path d="${botReflectPath}" fill="rgba(255,248,236,0.58)" filter="url(#${uid}_softBlur)"/>
          <path d="M 422,67 Q 438,69 452,65" fill="none" stroke="rgba(255,255,255,0.86)" stroke-width="2.0" stroke-linecap="round" filter="url(#${uid}_softBlur)"/>
        </g>

        ${innerContent}
      </svg>
    `;
  };

  /**
   * 04 光学液玻 · 钛白镜圈
   * 精修要点：强化底部水波折射焦散光丝、优化通知正文右侧呼吸留白
   */
  renderers.optical_glass = function (ctx) {
    const { mode, env, t, notify } = ctx;
    const gem = DockDesign.getGemPalette(mode);
    const uid = `opt_${ctx.uid}`;
    const isDark = env === "dark" || env === "ide";

    const cpuArcTicks = [];
    for (let i = 0; i < 26; i++) {
      const deg = -110 + i * 11.5;
      const rad = (deg * Math.PI) / 180;
      const r1 = 16.5;
      const r2 = i % 5 === 0 ? 12.8 : 14.3;
      const x1 = 18 + Math.cos(rad) * r1;
      const y1 = 18 + Math.sin(rad) * r1;
      const x2 = 18 + Math.cos(rad) * r2;
      const y2 = 18 + Math.sin(rad) * r2;
      cpuArcTicks.push(`<line x1="${x1.toFixed(1)}" y1="${y1.toFixed(1)}" x2="${x2.toFixed(1)}" y2="${y2.toFixed(1)}" stroke="#8F8B85" stroke-width="${i % 5 === 0 ? "0.9" : "0.65"}" opacity="${i < 5 ? "0.88" : "0.45"}"/>`);
    }

    const gpuTicks = [];
    for (let i = 0; i < 19; i++) {
      const x = i * 2.9;
      const h = i % 6 === 0 ? 7.5 : i % 3 === 0 ? 5.5 : 3.8;
      gpuTicks.push(`<line x1="${x.toFixed(1)}" y1="${(12 - h).toFixed(1)}" x2="${x.toFixed(1)}" y2="12" stroke="#8A857E" stroke-width="0.85" opacity="0.72"/>`);
    }

    const eqBars = t.eq.slice(0, 6).map((v, i) => {
      const h = Math.round(10 + v * 20);
      const x = 442 + i * 5.6;
      const y = 70 - h / 2;
      return `<rect class="eq-bar" x="${x.toFixed(1)}" y="${y.toFixed(1)}" width="2.4" height="${h}" rx="1.2" fill="#5D5B58" opacity="${(0.55 + v * 0.4).toFixed(2)}"/>`;
    }).join("");

    let content = "";
    if (ctx.shellOnly) {
      content = "";
    } else if (mode === "compact") {
      content = `
        <g transform="translate(142, 48)">
          <text x="0" y="13" class="hud-label" font-size="10.5" fill="#7C7973">CPU</text>
          <text x="0" y="33" class="hud-value tnum" font-size="16" fill="#1E1E1D">${t.cpu}%</text>
          <g transform="translate(26, 4)">
            ${cpuArcTicks.join("")}
            <path d="M 18,1.5 A 16.5,16.5 0 0 1 28.5,5.2" fill="none" stroke="#3F3E3C" stroke-width="1.8" stroke-linecap="round"/>
          </g>
        </g>

        <g transform="translate(226, 48)">
          <text x="0" y="13" class="hud-label" font-size="10.5" fill="#7C7973">GPU</text>
          <text x="0" y="33" class="hud-value tnum" font-size="16" fill="#1E1E1D">${t.gpu}°</text>
          <g transform="translate(0, 38)">
            <circle cx="24" cy="1" r="2.2" fill="#C9643B"/>
            ${gpuTicks.join("")}
          </g>
        </g>

        <g transform="translate(302, 48)">
          <text x="0" y="13" class="hud-label" font-size="10.5" fill="#7C7973">SSD</text>
          <text x="0" y="33" class="hud-value tnum" font-size="16" fill="#1E1E1D">${t.ssd}</text>
          <path d="M 0,48 C 6,48 9,44 14,46 C 19,48 23,43 28,45 C 33,47 37,45 41,38 C 44,33 47,47 52,44 C 55,42 57,46 60,46" fill="none" stroke="#5A5854" stroke-width="1.25" stroke-linecap="round"/>
        </g>

        <g transform="translate(382, 48)">
          <text x="0" y="13" class="hud-label" font-size="10.5" fill="#7C7973">NET</text>
          <text x="0" y="30" class="hud-value tnum" font-size="13.5" fill="#5A6E88">↑ ${t.netUp}</text>
          <text x="0" y="47" class="hud-value tnum" font-size="13.5" fill="#1E1E1D">↓ ${t.netDown}</text>
        </g>

        <g>
          ${eqBars}
          <g class="hud-hit" data-action="expand" data-skin="optical_glass">
            <rect x="480" y="54" width="24" height="32" fill="transparent"/>
            <path d="M 487,67.5 L 492.5,73 L 498,67.5" fill="none" stroke="#4D4A46" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
          </g>
        </g>
      `;
    } else {
      content = `
        <g transform="translate(142, 50)">
          <circle cx="4" cy="11" r="3.4" fill="${gem.dot}"/>
          <text x="14" y="15" class="hud-cn-title" font-size="14" fill="#1D1D1C">${DockDesign.escapeHtml(notify.sender)}</text>
          <text x="72" y="14.5" class="hud-cn-body" font-size="11.5" fill="#7C7872">· ${DockDesign.escapeHtml(notify.app)}</text>
          <text x="0" y="36" class="hud-cn-body" font-size="12" fill="#4E4B47">${DockDesign.escapeHtml(notify.body.slice(0, 19))}…</text>
        </g>

        <g class="hud-hit" data-action="view" data-skin="optical_glass">
          <rect x="438" y="50" width="64" height="40" rx="20" fill="#ECE9E3" stroke="rgba(128,120,108,0.28)" stroke-width="1"/>
          <rect x="439" y="51" width="62" height="38" rx="19" fill="none" stroke="rgba(255,255,255,0.88)" stroke-width="1"/>
          <text x="470" y="74.5" text-anchor="middle" class="hud-cn-title" font-size="12.5" fill="${gem.accentText}">${notify.action}</text>
        </g>
      `;
    }

    return `
      <svg width="560" height="156" viewBox="0 0 560 156" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="光学液玻钛白镜圈灵动岛">
        <defs>
          <filter id="${uid}_shadow" filterUnits="userSpaceOnUse" x="-20" y="-20" width="600" height="196">
            <feDropShadow dx="10" dy="16" stdDeviation="12" flood-color="${isDark ? "#000000" : "#5A5248"}" flood-opacity="${isDark ? "0.62" : "0.24"}"/>
            <feDropShadow dx="1" dy="3" stdDeviation="2.5" flood-color="${isDark ? "#000000" : "#3E3830"}" flood-opacity="${isDark ? "0.45" : "0.16"}"/>
          </filter>
          <filter id="${uid}_caustic" x="-20%" y="-40%" width="140%" height="200%">
            <feGaussianBlur stdDeviation="3.4"/>
          </filter>
          <filter id="${uid}_soft" x="-25%" y="-25%" width="150%" height="150%">
            <feGaussianBlur stdDeviation="1.8"/>
          </filter>

          <linearGradient id="${uid}_titanium" x1="42" y1="24" x2="518" y2="116" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#D8D3CA"/>
            <stop offset="18%" stop-color="#F6F4EF"/>
            <stop offset="48%" stop-color="#B9B2A7"/>
            <stop offset="76%" stop-color="#E5E0D7"/>
            <stop offset="100%" stop-color="#9A9287"/>
          </linearGradient>

          <linearGradient id="${uid}_milkGlass" x1="0" y1="30" x2="0" y2="110" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FDFCFA"/>
            <stop offset="45%" stop-color="#F6F5F2"/>
            <stop offset="100%" stop-color="#EAE8E3"/>
          </linearGradient>

          <linearGradient id="${uid}_cupOuter" x1="66" y1="50" x2="112" y2="92" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FAF8F4"/>
            <stop offset="45%" stop-color="#C8C0B4"/>
            <stop offset="100%" stop-color="#877E72"/>
          </linearGradient>
          <radialGradient id="${uid}_cupWell" cx="50%" cy="50%" r="52%">
            <stop offset="68%" stop-color="#261A18"/>
            <stop offset="100%" stop-color="#6E665C"/>
          </radialGradient>

          <radialGradient id="${uid}_lens" cx="42%" cy="38%" r="58%">
            <stop offset="0%" stop-color="${gem.coreLight}"/>
            <stop offset="46%" stop-color="${gem.mid}"/>
            <stop offset="86%" stop-color="${gem.deep}"/>
            <stop offset="100%" stop-color="${gem.rim}"/>
          </radialGradient>
        </defs>

        <!-- 底部柔和暖白光学玻璃水波折射焦散丝 -->
        <g opacity="${isDark ? "0.18" : "0.94"}" filter="url(#${uid}_caustic)">
          <path d="M 106,116 C 164,132 204,117 268,125 C 334,132 414,126 476,115" fill="none" stroke="#FFFFFF" stroke-width="5.5" stroke-linecap="round"/>
          <path d="M 164,124 C 192,138 220,124 256,129" fill="none" stroke="#FFF9EE" stroke-width="3.6" stroke-linecap="round"/>
          <path d="M 380,124 C 412,134 446,126 474,117" fill="none" stroke="#FFFFFF" stroke-width="3.2" stroke-linecap="round"/>
        </g>

        <g filter="url(#${uid}_shadow)">
          <rect x="42" y="27" width="476" height="86" rx="43" fill="url(#${uid}_titanium)"/>
          <rect x="42.5" y="27.5" width="475" height="85" rx="42.5" fill="none" stroke="rgba(255,255,255,0.72)" stroke-width="1.1"/>
        </g>

        <rect x="47.5" y="32.5" width="465" height="75" rx="37.5" fill="#9A9389" opacity="0.45"/>
        <rect x="48.5" y="33.5" width="463" height="73" rx="36.5" fill="url(#${uid}_milkGlass)"/>
        <rect x="50" y="35" width="460" height="70" rx="35" fill="none" stroke="rgba(255,255,255,0.94)" stroke-width="1.6"/>
        <path d="M 86,35 L 474,35" stroke="rgba(255,255,255,0.96)" stroke-width="1.2" stroke-linecap="round"/>

        <!-- 左端香槟钛金车削镜头杯与光学宝石镜片 -->
        <g>
          <circle cx="90" cy="70" r="23.5" fill="rgba(78,70,60,0.22)" filter="url(#${uid}_soft)"/>
          <circle cx="89" cy="70" r="22.5" fill="url(#${uid}_cupOuter)" stroke="rgba(120,110,98,0.45)" stroke-width="0.9"/>
          <circle cx="89" cy="70" r="16.5" fill="url(#${uid}_cupWell)"/>
          <circle cx="89" cy="70" r="14.2" fill="url(#${uid}_lens)"/>
          <path d="M 82,77.5 A 10,10 0 0 0 96,77.5" fill="none" stroke="rgba(255,232,216,0.48)" stroke-width="1.5" stroke-linecap="round"/>
          <path d="M 80,64 A 11,11 0 0 1 92,58.5" fill="none" stroke="rgba(255,255,255,0.68)" stroke-width="1.35" stroke-linecap="round"/>
        </g>

        ${content}
      </svg>
    `;
  };

  /**
   * 05 白瓷机甲 · 冰晶分体
   * 精修要点：
   * - 通知态右翼片去除多余小折角，改为顶部翠色极简微灯条 + 居中「查看」
   * - 加强冰晶透明棱角切面高光，更贴近参考图冷峻未来白瓷质感
   */
  renderers.mecha_frost = function (ctx) {
    const { mode, env, t, notify } = ctx;
    const gem = DockDesign.getGemPalette(mode);
    const uid = `fst_${ctx.uid}`;
    const isDark = env === "dark" || env === "ide";

    const mainOuter = [
      "M 140,26 L 236,26 L 244,32 L 322,32 L 330,26 L 444,26",
      "Q 456,26 452,38 L 434,94 Q 430,106 416,106",
      "L 326,106 L 318,100 L 232,100 L 224,106 L 122,106",
      "Q 110,106 114,94 L 126,46 Q 130,26 140,26 Z"
    ].join(" ");

    const wingOuter = [
      "M 474,36 Q 480,28 490,28 L 512,28 Q 522,28 520,39",
      "L 512,92 Q 510,105 496,105 L 466,105 Q 456,105 459,93",
      "L 468,48 Q 470,40 474,36 Z"
    ].join(" ");

    const tabOuter = "M 252,115 L 298,115 Q 304,115 302,121 L 298,131 Q 295,136 289,136 L 261,136 Q 255,136 252,131 L 248,121 Q 246,115 252,115 Z";

    const ssdHeights = [5, 8, 12, 7, 13, 10, 14, 9, 11, 6, 8, 10, 7, 5, 6];
    const ssdBars = ssdHeights.map((h, i) => {
      const x = i * 3.1;
      return `<rect x="${x.toFixed(1)}" y="${(15 - h).toFixed(1)}" width="1.6" height="${h}" rx="0.8" fill="${i < 8 ? "#6B7C96" : "#BAC5D4"}"/>`;
    }).join("");

    const eqBars = t.eq.slice(0, 6).map((v, i) => {
      const h = Math.round(11 + v * 22);
      const x = 472 + i * 5.6;
      const y = 67 - h / 2;
      return `<rect class="eq-bar" x="${x.toFixed(1)}" y="${y.toFixed(1)}" width="2.4" height="${h}" rx="1.2" fill="url(#${uid}_eq)"/>`;
    }).join("");

    let mainContent = "";
    let wingContent = "";
    if (ctx.shellOnly) {
      mainContent = "";
      wingContent = "";
    } else if (mode === "compact") {
      mainContent = `
        <g transform="translate(142, 46)">
          <text x="0" y="12" class="hud-label" font-size="10.5" fill="#7D8898">CPU</text>
          <text x="0" y="31" class="hud-value tnum" font-size="15.5" fill="#1C232E">${t.cpu}%</text>
          <rect x="0" y="42" width="44" height="3.2" rx="1.6" fill="#DCE3EE"/>
          <rect x="0" y="42" width="10" height="3.2" rx="1.6" fill="#5D7FD9"/>
        </g>
        <g transform="translate(208, 46)">
          <text x="0" y="12" class="hud-label" font-size="10.5" fill="#7D8898">GPU</text>
          <text x="0" y="31" class="hud-value tnum" font-size="15.5" fill="#1C232E">${t.gpu}°</text>
          <path d="M 0,46 C 12,48 22,45 30,40 C 37,36 44,39 50,43 L 50,49 L 0,49 Z" fill="url(#${uid}_gpuArea)"/>
          <path d="M 0,46 C 12,48 22,45 30,40 C 37,36 44,39 50,43" fill="none" stroke="#E0674C" stroke-width="1.6" stroke-linecap="round"/>
        </g>
        <g transform="translate(282, 46)">
          <text x="0" y="12" class="hud-label" font-size="10.5" fill="#7D8898">SSD</text>
          <text x="0" y="31" class="hud-value tnum" font-size="15.5" fill="#1C232E">${t.ssd}</text>
          <g transform="translate(0, 35)">${ssdBars}</g>
        </g>
        <g transform="translate(356, 46)">
          <text x="0" y="12" class="hud-label" font-size="10.5" fill="#7D8898">NET</text>
          <text x="0" y="29" class="hud-value tnum" font-size="13.5" fill="#3C6EE0">↑ ${t.netUp}</text>
          <text x="0" y="46" class="hud-value tnum" font-size="13.5" fill="#1C232E">↓ ${t.netDown}</text>
        </g>
      `;
      wingContent = eqBars;
    } else {
      mainContent = `
        <g transform="translate(144, 48)">
          <circle cx="4" cy="11" r="3.4" fill="${gem.dot}"/>
          <text x="14" y="15" class="hud-cn-title" font-size="14" fill="#1A222D">${DockDesign.escapeHtml(notify.sender)}</text>
          <text x="72" y="14.5" class="hud-cn-body" font-size="11.5" fill="#7A8596">· ${DockDesign.escapeHtml(notify.app)}</text>
          <text x="0" y="37" class="hud-cn-body" font-size="12" fill="#465263">${DockDesign.escapeHtml(notify.body.slice(0, 20))}…</text>
        </g>
      `;
      wingContent = `
        <g class="hud-hit" data-action="view" data-skin="mecha_frost">
          <path d="${wingOuter}" fill="transparent"/>
          <rect x="480" y="49" width="20" height="2.8" rx="1.4" fill="${gem.dot}" opacity="0.9"/>
          <text x="490" y="75" text-anchor="middle" class="hud-cn-title" font-size="12.5" fill="${gem.accentText}">${notify.action}</text>
        </g>
      `;
    }

    return `
      <svg width="580" height="156" viewBox="0 0 580 156" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="白瓷机甲冰晶分体灵动岛">
        <defs>
          <filter id="${uid}_shadow" filterUnits="userSpaceOnUse" x="-20" y="-20" width="620" height="196">
            <feDropShadow dx="4" dy="10" stdDeviation="8" flood-color="${isDark ? "#000000" : "#5B6D84"}" flood-opacity="${isDark ? "0.58" : "0.22"}"/>
            <feDropShadow dx="0" dy="2" stdDeviation="1.8" flood-color="${isDark ? "#000000" : "#3E4F65"}" flood-opacity="${isDark ? "0.45" : "0.14"}"/>
          </filter>
          <filter id="${uid}_soft" x="-40%" y="-40%" width="180%" height="180%">
            <feGaussianBlur stdDeviation="3.4"/>
          </filter>

          <linearGradient id="${uid}_iceRim" x1="110" y1="24" x2="520" y2="108" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFFFF"/>
            <stop offset="28%" stop-color="#C0CFE2"/>
            <stop offset="56%" stop-color="#F8FBFF"/>
            <stop offset="82%" stop-color="#96ABC6"/>
            <stop offset="100%" stop-color="#EAF1F8"/>
          </linearGradient>

          <linearGradient id="${uid}_porcelain" x1="0" y1="26" x2="0" y2="106" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFFFF"/>
            <stop offset="52%" stop-color="#F3F6FA"/>
            <stop offset="100%" stop-color="#E3EAF2"/>
          </linearGradient>

          <radialGradient id="${uid}_core" cx="44%" cy="40%" r="58%">
            <stop offset="0%" stop-color="${gem.coreLight}"/>
            <stop offset="60%" stop-color="${gem.mid}"/>
            <stop offset="100%" stop-color="${gem.deep}"/>
          </radialGradient>

          <linearGradient id="${uid}_gpuArea" x1="0" y1="36" x2="0" y2="49" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#E87255" stop-opacity="0.28"/>
            <stop offset="100%" stop-color="#E87255" stop-opacity="0"/>
          </linearGradient>
          <linearGradient id="${uid}_eq" x1="0" y1="50" x2="0" y2="85" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#7696CE"/>
            <stop offset="100%" stop-color="#3E5C9E"/>
          </linearGradient>
        </defs>

        <!-- 模块 1：左独立冰晶圆环核 -->
        <g filter="url(#${uid}_shadow)">
          <circle cx="66" cy="66" r="27" fill="url(#${uid}_iceRim)" stroke="rgba(148,168,192,0.58)" stroke-width="1"/>
          <circle cx="66" cy="66" r="22.5" fill="url(#${uid}_porcelain)" stroke="rgba(255,255,255,0.96)" stroke-width="1.3"/>
          <circle cx="66" cy="66" r="13.5" fill="${gem.caustic}" filter="url(#${uid}_soft)"/>
          <circle cx="66" cy="66" r="9.6" fill="url(#${uid}_core)"/>
          <path d="M 60,62 A 7,7 0 0 1 70,60" fill="none" stroke="rgba(255,255,255,0.7)" stroke-width="1.25" stroke-linecap="round"/>
        </g>

        <!-- 模块 2：中央斜切装甲白瓷冰晶主舱 -->
        <g filter="url(#${uid}_shadow)">
          <path d="${mainOuter}" fill="url(#${uid}_iceRim)" stroke="rgba(136,158,186,0.62)" stroke-width="1.15"/>
          <path d="${mainOuter}" fill="url(#${uid}_porcelain)" transform="scale(0.972 0.895)" style="transform-origin: 282px 66px;"/>
          <path d="${mainOuter}" fill="none" stroke="rgba(255,255,255,0.98)" stroke-width="1.4" transform="scale(0.974 0.902)" style="transform-origin: 282px 66px;"/>
          <!-- 冰晶棱角锋利冷白切光 -->
          <path d="M 142,27.5 L 234,27.5 M 332,27.5 L 442,27.5" stroke="#FFFFFF" stroke-width="1.6" stroke-linecap="round"/>
        </g>

        <!-- 模块 3：右侧独立悬浮斜切冰晶副翼 -->
        <g filter="url(#${uid}_shadow)">
          <path d="${wingOuter}" fill="url(#${uid}_iceRim)" stroke="rgba(136,158,186,0.62)" stroke-width="1.15"/>
          <path d="${wingOuter}" fill="url(#${uid}_porcelain)" transform="scale(0.86 0.90)" style="transform-origin: 490px 66px;"/>
          <path d="${wingOuter}" fill="none" stroke="rgba(255,255,255,0.96)" stroke-width="1.3" transform="scale(0.87 0.91)" style="transform-origin: 490px 66px;"/>
        </g>

        <!-- 模块 4：底部居中独立悬浮展开盾片 -->
        <g class="hud-hit" data-action="expand" data-skin="mecha_frost" filter="url(#${uid}_shadow)">
          <path d="${tabOuter}" fill="url(#${uid}_porcelain)" stroke="rgba(148,168,194,0.58)" stroke-width="1"/>
          <path d="M 270,123.5 L 275,128.5 L 280,123.5" fill="none" stroke="#4D5C70" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
        </g>

        ${mainContent}
        ${wingContent}
      </svg>
    `;
  };

  /**
   * 07 新月冰弧 · 悬浮玻璃
   * 精修要点：
   * - 加深饱满月腹净空（中腹垂直净高扩大 14px），确保常态图表与通知双行文字 100% 悬浮居中不碰下底弧
   * - 右翼通知「查看」键与左翼晶核严格对称平衡
   */
  renderers.crescent_glass = function (ctx) {
    const { mode, env, t, notify } = ctx;
    const gem = DockDesign.getGemPalette(mode);
    const uid = `crs_${ctx.uid}`;
    const isDark = env === "dark" || env === "ide";

    // 加厚优雅月腹弯月吹制水晶弓路径
    const crescentPath = [
      "M 34,32",
      "C 40,21 56,23 76,30",
      "C 164,54 396,54 484,30",
      "C 504,23 520,21 526,32",
      "C 532,43 520,62 496,79",
      "C 416,130 144,130 64,79",
      "C 40,62 28,43 34,32 Z"
    ].join(" ");

    // 中腹自然渐隐乳白光学柔雾承托区
    const frostMidPath = [
      "M 110,44",
      "C 202,65 358,65 450,44",
      "C 462,62 448,88 418,103",
      "C 340,124 220,124 142,103",
      "C 112,88 98,62 110,44 Z"
    ].join(" ");

    // 底部居中独立晶莹水滴心形展开坠
    const dropPath = "M 268,132 Q 280,128 292,132 Q 297,136 294,142 L 284,152 Q 280,155 276,152 L 266,142 Q 263,136 268,132 Z";

    const ssdCols = [3, 6, 4, 9, 6, 11, 8, 5, 7, 4, 6, 3, 5, 4];
    const ssdSvg = ssdCols.map((h, i) => {
      return `<rect x="${i * 3.1}" y="${12 - h}" width="1.6" height="${h}" rx="0.8" fill="${i < 7 ? "#6772C2" : "#B5BEDB"}"/>`;
    }).join("");

    const eqBars = t.eq.slice(0, 6).map((v, i) => {
      const h = Math.round(9 + v * 17);
      const x = 456 + i * 5.2;
      const y = 58 - h / 2;
      return `<rect class="eq-bar" x="${x.toFixed(1)}" y="${y.toFixed(1)}" width="2.2" height="${h}" rx="1.1" fill="url(#${uid}_eq)"/>`;
    }).join("");

    let content = "";
    if (ctx.shellOnly) {
      content = "";
    } else if (mode === "compact") {
      content = `
        <g transform="translate(154, 60)">
          <text x="16" y="10" text-anchor="middle" class="hud-label" font-size="10" fill="#6F7B90">CPU</text>
          <text x="16" y="28" text-anchor="middle" class="hud-value tnum" font-size="14.5" fill="#182132">${t.cpu}%</text>
          <path d="M -2,36 Q 16,44 36,36" fill="none" stroke="rgba(105,124,158,0.34)" stroke-width="1.5" stroke-linecap="round"/>
          <path d="M -2,36 Q 4,39 10,40" fill="none" stroke="#3F74E0" stroke-width="1.8" stroke-linecap="round"/>
        </g>

        <g transform="translate(224, 64)">
          <text x="16" y="10" text-anchor="middle" class="hud-label" font-size="10" fill="#6F7B90">GPU</text>
          <text x="16" y="28" text-anchor="middle" class="hud-value tnum" font-size="14.5" fill="#182132">${t.gpu}°</text>
          <path d="M -2,36 Q 16,43 36,36" fill="none" stroke="rgba(105,124,158,0.30)" stroke-width="1.5" stroke-linecap="round"/>
          <path d="M -2,36 Q 10,41 21,40" fill="none" stroke="#E66444" stroke-width="2" stroke-linecap="round"/>
        </g>

        <g transform="translate(292, 64)">
          <text x="20" y="10" text-anchor="middle" class="hud-label" font-size="10" fill="#6F7B90">SSD</text>
          <text x="20" y="28" text-anchor="middle" class="hud-value tnum" font-size="14.5" fill="#182132">${t.ssd}</text>
          <g transform="translate(0, 31)">${ssdSvg}</g>
        </g>

        <g transform="translate(362, 57)">
          <text x="14" y="10" text-anchor="middle" class="hud-label" font-size="10" fill="#6F7B90">NET</text>
          <text x="14" y="25" text-anchor="middle" class="hud-value tnum" font-size="12.5" fill="#3C6EE0">↑ ${t.netUp}</text>
          <text x="14" y="40" text-anchor="middle" class="hud-value tnum" font-size="12.5" fill="#182132">↓ ${t.netDown}</text>
        </g>

        <g>${eqBars}</g>
      `;
    } else {
      content = `
        <!-- 严格居于月腹光学内衬正中，远离下底弧 -->
        <g transform="translate(154, 62)">
          <circle cx="4" cy="11" r="3.4" fill="${gem.dot}"/>
          <text x="14" y="15" class="hud-cn-title" font-size="13.5" fill="#182132">${DockDesign.escapeHtml(notify.sender)}</text>
          <text x="72" y="14.5" class="hud-cn-body" font-size="11" fill="#6E7B91">· ${DockDesign.escapeHtml(notify.app)}</text>
          <text x="0" y="34" class="hud-cn-body" font-size="12" fill="#3F4D63">${DockDesign.escapeHtml(notify.body.slice(0, 19))}…</text>
        </g>

        <g class="hud-hit" data-action="view" data-skin="crescent_glass">
          <rect x="444" y="44" width="54" height="28" rx="14" fill="rgba(255,255,255,0.72)" stroke="rgba(115,134,166,0.36)" stroke-width="1"/>
          <text x="471" y="62.5" text-anchor="middle" class="hud-cn-title" font-size="12" fill="${gem.accentText}">${notify.action}</text>
        </g>
      `;
    }

    return `
      <svg width="560" height="170" viewBox="0 0 560 170" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="新月冰弧悬浮玻璃灵动岛">
        <defs>
          <filter id="${uid}_shadow" filterUnits="userSpaceOnUse" x="-20" y="-20" width="600" height="210">
            <feDropShadow dx="0" dy="12" stdDeviation="10" flood-color="${isDark ? "#000000" : "#5D6F8A"}" flood-opacity="${isDark ? "0.60" : "0.22"}"/>
            <feDropShadow dx="0" dy="2" stdDeviation="2" flood-color="${isDark ? "#000000" : "#44546C"}" flood-opacity="${isDark ? "0.40" : "0.12"}"/>
          </filter>
          <filter id="${uid}_soft" x="-30%" y="-30%" width="160%" height="160%">
            <feGaussianBlur stdDeviation="2.6"/>
          </filter>

          <linearGradient id="${uid}_arcGlass" x1="0" y1="22" x2="0" y2="128" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="${isDark ? "0.52" : "0.42"}"/>
            <stop offset="55%" stop-color="#EDF4FC" stop-opacity="${isDark ? "0.38" : "0.24"}"/>
            <stop offset="100%" stop-color="#D9E6F5" stop-opacity="${isDark ? "0.48" : "0.34"}"/>
          </linearGradient>

          <radialGradient id="${uid}_frostMid" cx="50%" cy="54%" r="54%">
            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="${isDark ? "0.94" : "0.88"}"/>
            <stop offset="72%" stop-color="#F5F8FD" stop-opacity="${isDark ? "0.84" : "0.72"}"/>
            <stop offset="100%" stop-color="#EAF1FA" stop-opacity="0.06"/>
          </radialGradient>

          <radialGradient id="${uid}_core" cx="42%" cy="38%" r="58%">
            <stop offset="0%" stop-color="${gem.coreLight}"/>
            <stop offset="58%" stop-color="${gem.mid}"/>
            <stop offset="100%" stop-color="${gem.deep}"/>
          </radialGradient>

          <linearGradient id="${uid}_eq" x1="0" y1="44" x2="0" y2="70" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#607EDB"/>
            <stop offset="100%" stop-color="#484FB5"/>
          </linearGradient>
        </defs>

        <g filter="url(#${uid}_shadow)">
          <path d="${crescentPath}" fill="url(#${uid}_arcGlass)"/>
          <path d="${crescentPath}" fill="none" stroke="rgba(120,142,172,0.58)" stroke-width="1.8"/>
          <path d="${crescentPath}" fill="none" stroke="rgba(255,255,255,0.94)" stroke-width="1.5" transform="scale(0.99 0.94)" style="transform-origin: 280px 76px;"/>
        </g>

        <path d="${frostMidPath}" fill="url(#${uid}_frostMid)"/>
        <path d="M 60,34 C 168,58 392,58 500,34" fill="none" stroke="rgba(255,255,255,0.95)" stroke-width="1.6" stroke-linecap="round"/>

        <!-- 左月翼透明凹窝与红/翠晶核 -->
        <g>
          <circle cx="84" cy="56" r="14.5" fill="rgba(255,255,255,0.5)" stroke="rgba(130,152,182,0.48)" stroke-width="1.1"/>
          <circle cx="84" cy="56" r="12.2" fill="none" stroke="rgba(255,255,255,0.9)" stroke-width="1"/>
          <circle cx="84" cy="56" r="8.2" fill="${gem.caustic}" filter="url(#${uid}_soft)"/>
          <circle cx="84" cy="56" r="6.4" fill="url(#${uid}_core)"/>
        </g>

        <!-- 底部居中独立晶莹水滴心形展开坠 -->
        <g class="hud-hit" data-action="expand" data-skin="crescent_glass" filter="url(#${uid}_shadow)">
          <path d="${dropPath}" fill="rgba(248,252,255,0.84)" stroke="rgba(132,152,180,0.58)" stroke-width="1.2"/>
          <path d="${dropPath}" fill="none" stroke="rgba(255,255,255,0.95)" stroke-width="0.9" transform="scale(0.86)" style="transform-origin: 280px 141px;"/>
          <path d="M 275.5,138.5 L 280,143 L 284.5,138.5" fill="none" stroke="#4F5E74" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
        </g>

        ${content}
      </svg>
    `;
  };
})(window);
