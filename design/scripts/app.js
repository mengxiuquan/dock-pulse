/* ==========================================================================
   Dock Pulse 实体器物视觉评审台 — 交互控制与实时微动引擎
   ========================================================================== */
(function (global) {
  const DockDesign = global.DockDesign;
  if (!DockDesign) return;

  const params = new URLSearchParams(window.location.search);
  const state = {
    globalMode: ["compact", "wechat", "privacy"].includes(params.get("mode")) ? params.get("mode") : "compact",
    globalEnv: ["auto", "warm", "dark", "ide"].includes(params.get("env")) ? params.get("env") : "auto",
    scale: params.get("scale") === "1.35" ? 1.35 : 1,
    cardOverrides: {},         // { [skinId]: { mode?: string } }
    uidCounter: 0
  };

  const galleryEl = document.getElementById("gallery");

  /**
   * 计算单张卡片当前生效的状态与背景表面
   */
  function resolveCardState(skin) {
    const ov = state.cardOverrides[skin.id] || {};
    const mode = ov.mode || state.globalMode;
    const env = state.globalEnv === "auto" ? skin.defaultEnv : state.globalEnv;
    return { mode, env };
  }

  /**
   * 渲染单个器物的 SVG 字符串
   */
  function renderSkinSvg(skin, mode, env) {
    const fn = DockDesign.renderers[skin.id];
    if (!fn) return "";
    state.uidCounter += 1;
    const notify = mode === "privacy"
      ? DockDesign.NOTIFICATIONS.privacy
      : DockDesign.NOTIFICATIONS.wechat;
    return fn({
      uid: state.uidCounter,
      mode,
      env,
      t: DockDesign.TELEMETRY,
      notify
    });
  }

  /**
   * 构建全部 7 张器物摄影棚陈列卡片
   */
  function buildGallery() {
    galleryEl.innerHTML = DockDesign.SKINS.map((skin) => {
      const { mode, env } = resolveCardState(skin);
      const isWechat = mode === "wechat";
      const isPrivacy = mode === "privacy";

      return `
        <article class="specimen" data-skin-id="${skin.id}">
          <header class="specimen__head">
            <div class="specimen__meta">
              <span class="specimen__index">${skin.index}</span>
              <h2 class="specimen__name">${skin.name}</h2>
              <span class="specimen__size">${skin.sizeLabel}</span>
            </div>
            <div class="specimen__actions">
              <button type="button" class="ghost-btn ${isWechat ? "is-wechat" : ""}" data-card-mode="wechat" data-skin="${skin.id}">
                ${isWechat ? "正在展示微信通知" : "测试微信通知"}
              </button>
              <button type="button" class="ghost-btn ${isPrivacy ? "is-on" : ""}" data-card-mode="privacy" data-skin="${skin.id}">
                ${isPrivacy ? "正在展示隐私态" : "隐私防窥"}
              </button>
            </div>
          </header>

          <div class="stage ${state.scale > 1 ? "stage--scale-up" : ""}" data-surface="${env}">
            <div class="object-mount" style="transform: scale(${state.scale});">
              ${renderSkinSvg(skin, mode, env)}
            </div>
            <div class="stage-toast" role="status" aria-live="polite"></div>
          </div>

          <footer class="specimen__foot">
            <div><strong>材质工艺</strong>${skin.craftNote}</div>
            <div><strong>原生通知适配</strong>${skin.notifyNote}</div>
          </footer>
        </article>
      `;
    }).join("");
  }

  /**
   * 仅刷新某张卡片（不重建整页，切换瞬时顺滑）
   */
  function refreshCard(skinId) {
    const skin = DockDesign.SKINS.find((s) => s.id === skinId);
    const card = galleryEl.querySelector(`.specimen[data-skin-id="${skinId}"]`);
    if (!skin || !card) return;

    const { mode, env } = resolveCardState(skin);
    const stage = card.querySelector(".stage");
    const mount = card.querySelector(".object-mount");
    stage.setAttribute("data-surface", env);
    stage.classList.toggle("stage--scale-up", state.scale > 1);
    mount.style.transform = `scale(${state.scale})`;
    mount.innerHTML = renderSkinSvg(skin, mode, env);

    const btnWechat = card.querySelector('[data-card-mode="wechat"]');
    const btnPrivacy = card.querySelector('[data-card-mode="privacy"]');
    btnWechat.classList.toggle("is-wechat", mode === "wechat");
    btnWechat.textContent = mode === "wechat" ? "正在展示微信通知" : "测试微信通知";
    btnPrivacy.classList.toggle("is-on", mode === "privacy");
    btnPrivacy.textContent = mode === "privacy" ? "正在展示隐私态" : "隐私防窥";
  }

  function refreshAll() {
    DockDesign.SKINS.forEach((skin) => refreshCard(skin.id));
  }

  /**
   * 在对应展台右下角展示轻量反馈提示
   */
  function showStageToast(skinId, text) {
    const card = galleryEl.querySelector(`.specimen[data-skin-id="${skinId}"]`);
    if (!card) return;
    const toast = card.querySelector(".stage-toast");
    toast.textContent = text;
    toast.classList.add("is-visible");
    clearTimeout(toast._timer);
    toast._timer = setTimeout(() => {
      toast.classList.remove("is-visible");
    }, 1800);
  }

  /**
   * 绑定顶栏全局分段控制器
   */
  function bindToolbar() {
    document.querySelectorAll(".segmented").forEach((group) => {
      const control = group.getAttribute("data-control");
      group.addEventListener("click", (e) => {
        const btn = e.target.closest(".seg-btn");
        if (!btn) return;
        const val = btn.getAttribute("data-value");
        group.querySelectorAll(".seg-btn").forEach((b) => b.classList.toggle("is-active", b === btn));

        if (control === "mode") {
          state.globalMode = val;
          state.cardOverrides = {};
          refreshAll();
        } else if (control === "env") {
          state.globalEnv = val;
          refreshAll();
        } else if (control === "scale") {
          state.scale = parseFloat(val) || 1;
          refreshAll();
        }
      });
    });
  }

  /**
   * 绑定画廊内单卡状态按钮 + 器物内部物理按键（查看 / 展开）
   */
  function bindGalleryEvents() {
    galleryEl.addEventListener("click", (e) => {
      // 单卡顶部通知切换按钮
      const modeBtn = e.target.closest("[data-card-mode]");
      if (modeBtn) {
        const skinId = modeBtn.getAttribute("data-skin");
        const targetMode = modeBtn.getAttribute("data-card-mode");
        const skin = DockDesign.SKINS.find((s) => s.id === skinId);
        const current = resolveCardState(skin).mode;
        state.cardOverrides[skinId] = {
          mode: current === targetMode ? "compact" : targetMode
        };
        refreshCard(skinId);
        return;
      }

      // 器物内部物理可点击区域
      const hit = e.target.closest(".hud-hit");
      if (hit) {
        const action = hit.getAttribute("data-action");
        const skinId = hit.getAttribute("data-skin");
        if (action === "view") {
          showStageToast(skinId, "已触发：切回微信聊天窗口并自动收起通知");
          setTimeout(() => {
            state.cardOverrides[skinId] = { mode: "compact" };
            refreshCard(skinId);
          }, 950);
        } else if (action === "expand") {
          showStageToast(skinId, "已触发：展开进程网速排行与硬盘监控抽屉");
        }
      }
    });
  }

  /**
   * 轻量真实的声波微动（仅在硬件常驻态轻柔跳动，不刷新整个 DOM，保持丝滑零闪烁）
   */
  function startSubtleTelemetry() {
    let tick = 0;
    setInterval(() => {
      tick += 1;
      document.querySelectorAll(".specimen").forEach((card) => {
        const bars = card.querySelectorAll(".eq-bar");
        if (!bars.length) return;
        bars.forEach((bar, i) => {
          const base = 0.25 + 0.65 * Math.abs(Math.sin(tick * 0.42 + i * 0.88));
          const oldH = parseFloat(bar.getAttribute("height")) || 14;
          const oldY = parseFloat(bar.getAttribute("y")) || 60;
          const centerY = oldY + oldH / 2;
          const newH = Math.max(6, Math.round(8 + base * 20));
          // 对于底对齐（lab_acrylic）保持底端锚定，其他保持中心锚定
          const skinId = card.getAttribute("data-skin-id");
          if (skinId === "lab_acrylic") {
            bar.setAttribute("height", String(newH));
            bar.setAttribute("y", String(84 - newH));
          } else {
            bar.setAttribute("height", String(newH));
            bar.setAttribute("y", (centerY - newH / 2).toFixed(1));
          }
        });
      });
    }, 340);
  }

  function syncToolbarActive() {
    const map = {
      mode: state.globalMode,
      env: state.globalEnv,
      scale: String(state.scale)
    };
    document.querySelectorAll(".segmented").forEach((group) => {
      const val = map[group.getAttribute("data-control")];
      group.querySelectorAll(".seg-btn").forEach((b) => {
        b.classList.toggle("is-active", b.getAttribute("data-value") === val);
      });
    });
  }

  // 启动渲染
  syncToolbarActive();
  buildGallery();
  bindToolbar();
  bindGalleryEvents();
  startSubtleTelemetry();
})(window);
