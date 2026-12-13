# Dock Pulse

**极致轻量的 Windows 10 (1903+) / Windows 11 原生一体化硬件监控与桌面灵动岛。**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D4.svg)](#系统要求与下载)
[![Size](https://img.shields.io/badge/Portable%20EXE-~1.22%20MB-10B981.svg)](#性能与体积指标)
[![Rust](https://img.shields.io/badge/Built%20with-Rust%20%2B%20Direct2D%20%2B%20Baked%20PBR-orange.svg)](#从源码构建与打包)

纯原生 **Rust + Win32 + Direct3D 11 + 高精物理外壳烘焙混合管线 + Direct2D 1.1 / DirectWrite + DirectComposition + WASAPI Loopback + SMTC** 构建，**零浏览器内核、零 GC、静态链接 CRT（无需安装 VC++ 运行库）**。内置 **15 款实体器物拟物皮肤**（7 款主力器物采用 1.5x 工业产品级透明物理外壳直通渲染，彻底跳过每帧离屏阴影模糊 Pass；另 8 款由 3D SDF 物理光追实时缓存），全皮肤配备原生融合通知态与光学宝石变色核心。稳态 CPU 占用 **~0.049%**，任务管理器私有工作集仅 **~11 MB**，单文件便携 `.exe` 体积 **~1.22 MB**。

---

## 15 款 3D 物理光追拟物雕塑皮肤实机大阅兵（100% 原生实时渲染）

| 1. 黑钛机甲 · 琥珀仪表（默认） | 2. 液态水银 · 悬浮分体 |
| :---: | :---: |
| ![黑钛机甲](docs/images/craft-mecha.png) | ![液态水银分体](docs/images/craft-liquid.png) |

| 3. 赛博玻璃 · 真空灯管 | 4. 翡翠棱镜 · 黑曜水晶 |
| :---: | :---: |
| ![赛博真空灯管](docs/images/craft-tube.png) | ![翡翠多面水晶](docs/images/craft-crystal.png) |

| 5. 德系博朗 · 陶瓷铝壳 | 6. 瑞士制表 · 珍珠母贝（蓝钢指针） |
| :---: | :---: |
| ![德系博朗陶瓷](docs/images/craft-braun.png) | ![瑞士制表母贝](docs/images/craft-swiss.png) |

| 7. 皇家瓷蓝 · 鎏金浮雕 | 8. 意式洞石 · 实木格栅 |
| :---: | :---: |
| ![皇家瓷蓝浮雕](docs/images/craft-wedgwood.png) | ![意式洞石木栅](docs/images/craft-travertine.png) |

| 9. 欧式胡桃木 · 复古黄铜 | 10. 光学液玻 · 钛白镜圈 |
| :---: | :---: |
| ![欧式胡桃木](docs/images/pill-walnut.png) | ![光学液玻钛白镜圈](docs/images/craft-optical.png) |

| 11. 白瓷机甲 · 冰晶分体 | 12. 实验室铝 · 阶梯亚克力 |
| :---: | :---: |
| ![白瓷机甲冰晶分体](docs/images/craft-mecha-frost.png) | ![实验室铝阶梯亚克力](docs/images/craft-lab-acrylic.png) |

| 13. 琥珀液滴 · 吹制玻璃 | 14. 机械翻页 · 拉丝铝表 |
| :---: | :---: |
| ![琥珀液滴吹制玻璃](docs/images/craft-amber-drop.png) | ![机械翻页拉丝铝表](docs/images/craft-flip-clock.png) |

| 15. 新月冰弧 · 悬浮玻璃 | 一体化展开控制台（三联趋势卡 + 磁盘 / 进程网速） |
| :---: | :---: |
| ![新月冰弧悬浮玻璃](docs/images/craft-crescent.png) | ![一体化展开控制台](docs/images/console-expanded.png) |

### 原生皮肤融合通知实机效果（随当前皮肤材质与物理舱室自适应，绝不生硬卡壳）

| 琥珀吹制玻璃 · 微信通知态（左珠变翡翠凝珠，右尾泡化查看键） | 机械翻页铝表 · 微信通知态（滚花表冠变祖母绿，四窗融为机械大屏） |
| :---: | :---: |
| ![琥珀吹制玻璃通知](docs/images/notify-amber.png) | ![机械翻页铝表通知](docs/images/notify-flip.png) |

---

## 核心特性

- **极薄常驻、绝不打扰日常工作**：默认以 `36~38 DIP` 极薄液态水滴胶囊悬浮于屏幕顶边标题栏空白槽，不遮挡代码、浏览器标签或桌面图标；支持任意拖拽、`12px` 屏幕边缘磁吸与全局鼠标穿透。
- **15 款实体器物与极致拟物光影主题（右键菜单一键直选）**：黑钛机甲琥珀仪表 / 液态水银悬浮分体 / 赛博真空灯管 / 翡翠多面水晶 / 德系博朗陶瓷铝壳 / 瑞士制表珍珠母贝 / 皇家韦奇伍德瓷蓝浮雕 / 意式洞石胡桃木栅 / 欧式典藏胡桃木复古黄铜 / 光学液玻钛白镜圈 / 白瓷机甲冰晶分体 / 实验室铝阶梯亚克力 / 琥珀液滴吹制玻璃 / 机械翻页拉丝铝表 / 新月冰弧悬浮玻璃。统一引入左上 130° 主光源物理定向投影、近处接触闭塞影、物理内凹槽、金属微拉丝与玻璃焦散光效。
- **动态精密微仪表 + 上下行双路实时带宽**：
  - 常驻条集成 **CPU 刻度尺/弧环、GPU 真实温度可动指针弧表（随 30°C~95°C 实时偏转）、SSD 实时点阵/标尺**，以及上下双行等宽齐平的 **`↑上行 / ↓下行` 并发带宽**。
  - 单击展开一体化控制台，查看 `CPU / GPU / RAM` 轻盈大读数、30 秒历史趋势曲线、**进程网速排行** 与 **物理磁盘 / 外接 USB 硬盘盒读写明细**。
- **音乐封套氛围融合 & 桌面动态声波**：自动通过 Windows 原生 SMTC 读取网易云、QQ 音乐、汽水音乐、Spotify 等正在播放的曲名与真圆角专辑封面，提取封面主色柔和渗透，并由免提权 WASAPI Loopback 驱动 16 频段对称声纹（暗夜高定为双层流体丝带），静音 `1.5s` 自动停帧休眠。
- **即时通讯与系统通知弹落 + 隐私防窥模式**：零 DLL 注入、免管理员权限，整合 `RegisterShellHookWindow`（任务栏闪烁与后台角标）、WASAPI 进程提示音瞬态上升沿、Win10/11 通知中心增量解析与 UI Automation；支持 **4 处入口一键切换「通知隐私模式」**，投屏或开会时瞬时隐藏发件人与正文。

---

## 系统要求与下载

- **系统要求**：Windows 10（1903 及以上，64 位）或 Windows 11（64 位）。
- **零依赖绿色运行**：已静态链接 MSVC CRT，**无需安装 Visual C++ Redistributable**，无需管理员权限即可运行核心监控与声波功能。

### 普通用户快速上手（3 步开箱即用）

1. 前往本仓库右侧的 **[Releases](https://github.com/mengxiuquan/dock-pulse/releases)** 页面下载最新的 `dock-pulse.exe`（或绿色便携压缩包）。
2. 将 `dock-pulse.exe` 放到任意文件夹，**直接双击运行**（首次运行会自动停靠在屏幕顶边正中央，并在同目录生成可读配置文件 `config.toml`；若放在只读目录则自动回退存至 `%APPDATA%\dock-pulse\config.toml`）。
3. **右键点击灵动岛本体或系统托盘图标**，即可切换主题、开启开机自启、切换隐私模式或退出程序。

---

## 详细使用方式

### 1. 基础交互与手势

| 操作 | 效果 |
| --- | --- |
| **按住极薄胶囊空白处拖动** | 自由移动至屏幕任意位置（距屏幕边缘 `12px` 内自动磁吸对齐并自动记住位置） |
| **单击 `NET` 区域** | 弹性展开控制台并直接进入 **进程网速排行** Tab |
| **单击 `SSD` 区域** | 弹性展开控制台并直接进入 **磁盘 / 外接硬盘盒明细** Tab |
| **单击右侧小箭头 `⌄` / `⌃`** | 展开或收起一体化控制台（展开后点击桌面外部任意位置或按 `ESC` 也会自动收起） |
| **单击左侧专辑封面** | 快速切换当前播放器的 **播放 / 暂停** |
| **单击展开控制台顶栏「明文 / 隐私」按钮** | 一键切换全局通知隐私防窥模式（右键菜单与 `Ctrl + Alt + P` 同步控制） |
| **单击通知横幅 /「查看」** | 立即前置跳转到对应聊天软件（如微信 / QQ）并收起横幅 |
| **右键灵动岛本体或右下角托盘图标** | 呼出完整简体中文功能菜单 |

### 2. 全局快捷键一览

| 快捷键 | 功能 |
| --- | --- |
| `Ctrl + Alt + N` | 一键展开 / 收起一体化高奢控制台（进程网速排行 & 磁盘明细） |
| `Ctrl + Alt + P` | 一键切换 **通知隐私模式**（隐藏 / 显示发件人与消息内容） |
| `Ctrl + Alt + L` | 一键锁定位置并开启 / 关闭 **全窗口鼠标穿透**（穿透后鼠标点击直接落到底层软件） |

### 3. 进程网速排行（零弹窗按需提权）

- **默认免管理员权限启动**：展开「进程网速排行」时展示各联网进程的实时活跃 TCP/UDP 连接数排行，全程不弹 UAC。
- **需要精确到每进程 `KB/s` 速率时**：点击控制台底部的 **「以管理员身份启用精确进程网速」** 按钮完成一次按需 UAC 提权即可启用原生内核 ETW 网络流量追踪。**仅在展开网络 Tab 时按需启停 ETW，收起控制台立即释放内核会话句柄，零后台残留开销。**

### 4. 微信 / QQ / 系统通知与隐私模式说明

- **支持来源**：微信 4.x / 3.x、企业微信、QQ / TIM、飞书、钉钉以及所有 Windows 10/11 原生 Toast 通知。
- **隐私模式一键防窥**：开启后，无论来源为何，横幅一律隐藏发件人与正文，仅展示「`微信 · 收到 1 条新消息 · 隐私模式已隐藏内容`」。
- **关于发件人与正文预览的合规说明**：
  - 凡向 Windows 通知中心发送系统通知的应用（QQ、飞书、钉钉、企业微信、浏览器、邮件及开启系统横幅的微信版本），或微信 3.x 等暴露标准无障碍读屏树的应用，均会在非隐私模式下自动展示发件人与内容预览。
  - 部分新版自绘微信（如微信 4.2.x 默认未启用系统 Toast 且关闭公开无障碍节点）在不做任何内存注入或数据库破解的安全前提下，仅触发系统级提醒事件，灵动岛将展示「收到新的微信消息 · 点击直达聊天」，保障您的微信账号 **100% 零封号风控**。

### 5. CPU 温度与全传感器进阶支持

| 数据源 | 采集内容 | 权限要求 | 接入方式 |
| --- | --- | --- | --- |
| **Win32 原生 API** | CPU 占用、内存容量、全网卡净速、物理盘 & USB 硬盘盒吞吐 | 普通权限 | 内置兜底，开箱即用 |
| **NVML (`nvml.dll`)** | NVIDIA 显卡温度 / 负载 / 功耗 | 普通权限 | 自动加载系统 NVIDIA 驱动自带 DLL |
| **AMD ADL (`atiadlxx.dll`)** | AMD 显卡温度 / 负载 | 普通权限 | 自动加载 AMD 驱动自带 DLL |
| **HWiNFO64 SM2（推荐）** | 全平台 CPU 封装温度 / 主板 / SSD 温度 | 普通权限 | 运行 HWiNFO64 并在设置中开启 **Shared Memory Support**，程序自动热切换接管 |
| **PawnIO 驱动（可选）** | 脱离 HWiNFO 独立读取 Intel/AMD CPU MSR 温度 | 需安装 PawnIO | 安装开源签名驱动 [PawnIO](https://pawnio.eu/) 后自动识别启用 |

### 6. 配置文件 `config.toml` 说明

首次运行后自动生成 `config.toml`，手动修改后在右键菜单点击 **「重新加载配置」** 即可即时生效：

```toml
[window]
center_x = -1             # 胶囊本体水平中心 X（-1 配合 auto_center_top 自动顶边居中）
top_y = -1                # 胶囊本体顶边 Y
auto_center_top = true    # 是否自动顶边正居中
theme = "mecha_amber"     # mecha_amber | liquid_split | vacuum_tube | emerald_crystal | braun_ceramic | swiss_horology | wedgwood_porcelain | travertine_villa | european_walnut | optical_glass | mecha_frost | lab_acrylic | amber_drop | flip_clock | crescent_glass
backdrop = "solid_alpha"  # solid_alpha | acrylic
click_through = false     # 是否锁定位置并鼠标穿透
edge_snap = true          # 是否开启 12px 屏幕边缘自动磁吸
enable_audio_wave = true  # 是否开启桌面音乐封面与动态声波
notify_privacy_mode = false # 是否开启通知隐私防窥模式

[monitor]
interval_ms = 1000        # 硬件传感器轮询间隔（毫秒，范围 500 ~ 10000）
warn_temp_c = 65.0        # 高温琥珀预警阈值（°C）
crit_temp_c = 80.0        # 严重高温珊瑚红预警阈值（°C）
```

---

## 性能与体积指标

| 指标 | 实测结果 | 实现保障 |
| --- | --- | --- |
| **单文件体积** | **~1.22 MB** | 内嵌 7 款 1.5x 真透明高精物理外壳 + 15 款全皮肤 + 全皮肤原生融合通知，开启 `opt-level = "z"` + `lto = "fat"` + `strip = true` |
| **私有工作集内存** | **~11.0 MB** | 仅常驻当前 1 款活跃皮肤位图（切换即释放旧显存），阴影着色器与胡桃木贴图真懒加载，配合 `IDXGIDevice3::Trim()` 主动回收驱动冷页 |
| **稳态 CPU 占用** | **0.00% ~ 0.05%** | 主力器物直通主缓冲 1 次 GPU 贴图（零每帧离屏模糊），零堆 UTF-16 格式化，音频声波 30fps 节流，静音/锁屏自动停帧休眠 |
| **句柄稳定性** | **零递增泄漏** | 全链路 Win32 / COM RAII 自动管理，按需启停 ETW 与通知钩子 |
| **DPI 适配** | **100% ~ 250% 锐利** | 编译期嵌入 `PerMonitorV2` 清单 + 1.5x 超采样透明外壳 + Direct2D 1.1 / DirectWrite 亚像素抗锯齿渲染 |

---

## 从源码构建与打包

### 环境准备
- Windows 10 / 11 (x64)
- [Rust stable](https://rustup.rs/)（`x86_64-pc-windows-msvc` 工具链）
- Visual Studio Build Tools（勾选「使用 C++ 的桌面开发」与 Windows 10/11 SDK）

### 本地编译与测试

```powershell
# 运行全部 21 项单元测试
cargo test

# 编译静态 CRT 零运行库单文件 Release（产物位于 target\x86_64-pc-windows-msvc\release\dock-pulse.exe）
cargo build --release --target x86_64-pc-windows-msvc
```

### 一键打出绿色便携压缩包（ZIP + SHA256）

```powershell
# 自动执行测试 -> 编译静态单文件 -> 校验 < 2 MB -> 生成 dist\dock-pulse-v0.1.0-win64-portable.zip 与 .sha256
.\scripts\pack-portable.ps1 -Version v0.1.0
```

---

## 工程目录结构

```text
dock-pulse/
├── .cargo/config.toml            # +crt-static 静态链接 CRT 配置（零 VCRUNTIME140 依赖）
├── .github/workflows/            # GitHub Actions 自动测试、编译与 Tag Release 发布流
├── assets/shells/                # 7 款主力器物 1.5x 真透明物理外壳（供编译期零依赖嵌入）
├── design/                       # 交互式实体器物拟物视觉评审台与空壳烘焙源码（SVG/HTML）
├── scripts/pack-portable.ps1     # 一键本地绿色便携 ZIP 打包脚本
├── res/app.manifest              # PerMonitorV2 DPI 感知清单（由 build.rs 嵌入）
└── src/
    ├── main.rs                   # 入口：DPI 双保险、COM 初始化与单实例互斥锁
    ├── app/                      # 单窗体主事件循环、弹簧状态机、电源/锁屏休眠守护
    ├── anim/                     # ProMotion 自适应帧调度器与阻尼弹簧物理引擎
    ├── audio/                    # WASAPI Loopback 16 频段声波 + SMTC 曲目与封面拉取
    ├── config/                   # 轻量无 serde TOML 编解码与开机自启注册表管理
    ├── core/                     # 零堆 UTF-16 格式化器、定长环形缓冲与 WIC 图像解码
    ├── notify/                   # 四通道零侵入通知引擎（ShellHook / WASAPI / WPN / UIA）
    ├── render/                   # Direct3D11 + Direct2D 1.1 + DirectComposition + 高精混合渲染管线
    ├── sensors/                  # 多源硬件遥测（Win32 / NVML / ADL / HWiNFO / PawnIO / 磁盘 / ETW）
    ├── theme/                    # 15 款实体器物色盘与 4 DIP 几何栅格令牌
    └── window/                   # 无边框浮窗、阴影补偿 12px 边缘磁吸、原生中文托盘菜单
```

---

## 常见问题 FAQ

- **Q：如何彻底卸载？**
  - 右键灵动岛先取消勾选「开机自启动」（如曾开启），选择「退出 Dock Pulse」，随后直接删除 `dock-pulse.exe` 与同目录的 `config.toml` 即可，不留任何系统垃圾或驱动服务。
- **Q：开启鼠标穿透后点不到灵动岛怎么恢复拖动？**
  - 按全局快捷键 `Ctrl + Alt + L` 即可立刻解除穿透，或右键右下角系统托盘图标取消勾选「锁定位置与鼠标穿透」。
- **Q：为什么默认只看到 CPU 占用率而没有 CPU 温度？**
  - Windows 原生内核出于安全策略不向普通用户态开放 CPU 温度传感器；只需在后台运行 [HWiNFO64](https://www.hwinfo.com/) 并打开 `Shared Memory Support`，或安装 [PawnIO](https://pawnio.eu/) 签名驱动，Dock Pulse 无需重启即可自动切换显示实时 CPU 温度。

---

## 开源协议

本项目基于 [MIT License](LICENSE) 开源，欢迎提 Issue、PR 与 Star 支持。
