/* ==========================================================================
   Dock Pulse 实体器物元数据与状态模型
   ========================================================================== */
(function (global) {
  const DockDesign = (global.DockDesign = global.DockDesign || {});

  DockDesign.TELEMETRY = {
    cpu: 4,
    gpu: 46,
    ssd: "228K",
    netUp: "8K",
    netDown: "74K",
    eq: [0.42, 0.78, 0.56, 0.92, 0.48, 0.68, 0.34]
  };

  DockDesign.NOTIFICATIONS = {
    wechat: {
      app: "微信",
      sender: "林清许",
      body: "新版拟物设计评审图已发你，看下玻璃折射和翻页字号",
      action: "查看"
    },
    privacy: {
      app: "微信",
      sender: "微信消息",
      body: "收到 1 条新消息，点击解锁查看完整内容",
      action: "查看"
    }
  };

  /**
   * 7 款核心拟物器物清单（全部严格对齐参考工业设计图比例与工艺）
   */
  DockDesign.SKINS = [
    {
      id: "amber_drop",
      index: "01",
      name: "琥珀液滴 · 吹制玻璃",
      family: "glass",
      sizeLabel: "478 × 96 DIP",
      defaultEnv: "warm",
      craftNote: "手工吹制高透琥珀厚玻璃，双棱全内反射边与真实底部日光焦散；左端独立水晶球内悬浮磨砂珊瑚芯。",
      notifyNote: "左球珊瑚芯转为温润翡翠玉珠（无外发光），主双峰宽腹呈现消息，右端独立玻璃尾泡直接化作轻透「查看」微键。"
    },
    {
      id: "flip_clock",
      index: "02",
      name: "机械翻页 · 拉丝铝表",
      family: "metal",
      sizeLabel: "504 × 86 DIP",
      defaultEnv: "mist",
      craftNote: "哑光暖银阳极氧化 CNC 铝壳，跑道沉雕凹缝、冲压格间细线、60 齿滚花刻度表冠与 4 格上下分体机械翻页大字窗。",
      notifyNote: "左表冠红宝石镜切换为深邃祖母绿镜头，中央四窗翻转合体为宽幅翻页信息黑屏，右凹槽化作立体倒角实体「查看」微键。"
    },
    {
      id: "lab_acrylic",
      index: "03",
      name: "实验室铝 · 阶梯亚克力",
      family: "metal",
      sizeLabel: "496 × 88 DIP",
      defaultEnv: "warm",
      craftNote: "喷砂暖灰 CNC 铝底板配 C 型圆弧抱槽与独立悬浮红宝环，上覆阶梯斜切厚壁磨砂光学亚克力盖板与凹陷方形冰块声波腔。",
      notifyNote: "左端信号环灯芯切翡翠光学镜，阶梯亚克力板内整洁排布通知卡片，右侧凹陷冰块腔体化身磨砂物理按压键「查看」。"
    },
    {
      id: "optical_glass",
      index: "04",
      name: "光学液玻 · 钛白镜圈",
      family: "glass",
      sizeLabel: "476 × 86 DIP",
      defaultEnv: "warm",
      craftNote: "香槟暖钛拉丝金属包边环包裹厚壁乳白光学玻璃，底部带柔和暖白水波折射焦散；左杯嵌酒红石榴石镜头，内配精密微刻度仪表。",
      notifyNote: "左杯酒红镜切为祖母绿光学镜片，乳白玻璃面以杂志级留白排布通知，右端保留同心圆弧轻凹陷「查看」微键。"
    },
    {
      id: "mecha_frost",
      index: "05",
      name: "白瓷机甲 · 冰晶分体",
      family: "glass",
      sizeLabel: "506 × 96 DIP",
      defaultEnv: "mist",
      craftNote: "四件套悬浮分体造型：独立透明冰晶圆环核 + 斜切装甲白瓷主舱 + 独立斜切冰晶副翼 + 底部悬浮小盾形展开键，双层厚壁亚克力折射框。",
      notifyNote: "左环暖核切冷翠微核，中央白瓷主舱清晰承载消息正文，右侧独立悬浮的冰晶斜切副翼直接摇身化作专属「查看」触控翼片。"
    },
    {
      id: "mecha_amber",
      index: "06",
      name: "黑钛机甲 · 熔岩琥珀",
      family: "metal",
      sizeLabel: "516 × 82 DIP",
      defaultEnv: "dark",
      craftNote: "多面削切阳极黑钛合金装甲与 6 颗真铜内六角沉头微螺丝，上下极克制暖琥珀暗槽灯缝，中央高反光斜切纯黑光学视窗与弧形机械仪表。",
      notifyNote: "左侧战术光学红镜切换为深邃翡翠镜，中央纯黑高反光斜切玻璃屏直接切为战术消息窗，右斜切护甲舱变为实体压感「查看」微键。"
    },
    {
      id: "crescent_glass",
      index: "07",
      name: "新月冰弧 · 悬浮玻璃",
      family: "glass",
      sizeLabel: "510 × 106 DIP",
      defaultEnv: "mist",
      craftNote: "轻盈弯月吹制水晶弓与底部独立晶莹水滴心形展开坠；双折射冷白玻璃棱边内嵌自然渐隐的乳白光学柔雾承托层，数据随月弧舒展。",
      notifyNote: "左翼透明圆窝红核转为翠晶微核，月弧中央柔雾内衬舒展承载消息，右月翼顺应弧线化作轻透晶莹的「查看」交互微键。"
    }
  ];

  /**
   * 公共辅助：依据当前状态返回左端光学宝石核心三色阶（彻底告别廉价大白圆斑）
   */
  DockDesign.getGemPalette = function (mode) {
    if (mode === "wechat") {
      return {
        coreLight: "#6EE0A8",
        mid: "#1E9F62",
        deep: "#0A4A2B",
        rim: "#07341E",
        caustic: "rgba(96, 224, 158, 0.55)",
        accentText: "#167A4A",
        accentDarkBg: "#5EE2A0",
        dot: "#1FA164"
      };
    }
    if (mode === "privacy") {
      return {
        coreLight: "#EEF2F6",
        mid: "#9BA6B2",
        deep: "#55606C",
        rim: "#3A434D",
        caustic: "rgba(216, 226, 236, 0.48)",
        accentText: "#525D6B",
        accentDarkBg: "#C7D0DA",
        dot: "#8B96A4"
      };
    }
    return {
      coreLight: "#F57C58",
      mid: "#C93924",
      deep: "#5F100A",
      rim: "#350704",
      caustic: "rgba(232, 114, 72, 0.45)",
      accentText: "#C4552D",
      accentDarkBg: "#E88B52",
      dot: "#D45232"
    };
  };

  DockDesign.escapeHtml = function (str) {
    return String(str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  };
})(window);
