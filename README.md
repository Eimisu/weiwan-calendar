# 未完日历

以 Rust 和 Slint 实现的日历，采用液态玻璃、动态选日光晕和十二个月的中式意象。打开后直接进入日历，基础节日离线可用，官方休班安排在后台静默更新。

## 节日与休班

- 中国传统节日包括腊八、除夕、春节、元宵、清明、端午、七夕、中秋、重阳。二十四节气继续显示，冬至保留为节气。
- 美国常见节日包括新年、情人节、复活节、母亲节、父亲节、独立日、劳动节、万圣节、感恩节、平安夜、圣诞节。浮动日期按每年的星期规则计算。
- 日期下方的暖色文字表示中国传统节日，浅蓝色表示美国节日，薄荷绿表示节气。同一天有多个节日时，点选后可在详情卡查看全部名称。
- “休”表示传统节日的官方假期，“班”表示相应补班。已核实 2025—2027 年春节、清明、端午、中秋安排。点选日期可查看假期范围或补班原因，常规周末不额外标“休”。
- 传统节日日期支持 1901—2100 年。美国节日只标实际日期，不参与中国休班。界面无底部图例、更新状态、联网弹窗或错误提示。

2025 年中秋与其他假期合并，保留完整的合并放假范围及补班，界面称为“中秋合并假期”。其他非传统节日的假期不纳入标注，因此空白日期不能作为工作日判断。单位休假以实际安排为准。

## 静默更新

启动时检查当年和次年的官方通知，浏览其他年份时检查对应年份。应用持续打开时每小时检查是否到达刷新间隔，同一年最多每 6 小时请求一次。检索中国政府网政策库，仅接受 `https://www.gov.cn/zhengce/` 下的正式年度通知，不使用第三方民间调休接口。

下载采用 HTTPS 证书验证、18 秒超时和 512 KB 内容上限。解析完整的四类传统节日假期，核对有效日期、连续天数、范围冲突及补班后才替换缓存。成功结果原子写入应用私有目录。离线、无新通知或页面格式变化时继续使用已有缓存或内置数据，全程无界面提示。官方页面格式将来变化时可能需要更新应用的解析逻辑。

Android 仅增加 INTERNET 普通权限，无运行时授权弹窗。桌面版缓存位于 `~/.weiwan-calendar/holidays/`，Android 缓存位于应用私有 files/holiday-cache，不上传用户数据。日期来源、休班范围和复现方法见 [节日数据说明](data/README.md)。

## 设计与性能

- 手机竖屏采用单栏卡片，横屏或窗口足够宽时切换双栏。布局直接依据可用窗口尺寸，并提供 Redmi K80 Pro 与 OPPO Pad 4 Pro 尺寸的离屏预览。安卓系统栏、安全区和触控效果仍需实机验证。
- 液态玻璃使用双线性采样、圆润边缘折射、细微色散、方向高光和抗锯齿，中心保留轻微放大与柔和透光。每块玻璃最多约 24 万采样像素，壁纸和月令意象首次使用后缓存，触摸与选日不重算折射。
- 界面有约 150 ms 选中和触控反馈动画。日期文字位于玻璃层上方，确保清楚可读。
- 十二种月份意象为梅、灯、桃、雨、荷、蝉、竹、桂、雁、菊、霜、雪。
- 传统节日日期表仅 4,000 字节，不添加农历运行时依赖。年度节日和节气复用缓存，减少切月和选日时的重复计算。
- JPEG 保持压缩嵌入，移除启动封面及相关逻辑。Release 开启面向体积的优化、Thin LTO、单个代码生成单元和符号裁剪。
- 0.2.0 ARM64 测试 APK 为 9,565,594 字节，包含 HTTPS 自动更新后，较 0.1.3 的 11,777,434 字节减少约 18.8%（MB 按十进制计算，为 11.78 → 9.57 MB）。

## 本地预览

```sh
cargo run --bin weiwan-calendar
```

预览与正式界面使用相同的数据填充逻辑，支持指定日期和输出路径。

```sh
cargo run --bin preview
cargo run --bin preview -- --date 2026-02-17 --output previews/spring-festival.png
cargo run --bin preview -- --phone-landscape --date 2026-04-05
cargo run --bin preview -- --wide --date 2027-02-06
cargo test --locked --offline
cargo test --locked sync::tests::live_official_update_and_cache -- --ignored
```

默认预览显示 2026 年圣诞节。三种设备布局分别输出到 `previews/redmi-k80-pro.png`、`previews/redmi-k80-pro-landscape.png` 和 `previews/oppo-pad-4-pro.png`。`previews/spring-festival.png` 展示春节休班。使用 `python3 tools/sky.py` 可更新两张原创背景。

## Android

Rust/Slint Android NativeActivity 入口已配置，已生成 ARM64 测试 APK：`dist/weiwan-calendar-arm64-test.apk`。最低 Android 版本为 API 26，目标 API 为 34。该 APK 使用本机生成的 Android debug keystore 签名，适合本地安装测试，不适合作为正式发布签名。正式发布时应改用你自己的发布密钥。

Android 原生库按 16 KB ELF 页对齐方式链接，并静态链接 Skia 所需的 C++ 运行库。使用 Android NDK r30 或更新版本构建，可兼容采用 16 KB 内存页的 Android 设备。

界面文字优先通过 Android sans-serif 系统字体族渲染，并在 HyperOS 上额外将设备已有的 MiSans VF 与 MiSans L3 注册为应用字体回退。字体直接从系统分区读取，不复制到 APK。其他 Android 设备继续使用系统提供的 sans-serif 及其字体回退。

```sh
adb install -r dist/weiwan-calendar-arm64-test.apk
```

0.2.0 已在 Android 15 ARM64 的 16 KB 内存页模拟器上通过安装、直接冷启动到日历和月份切换，崩溃日志为空。已验证 Android 后台获取并缓存当年及次年通知，手机横竖屏与平板横屏已目视检查。`tools/android-smoke.py` 可复现启动测试。Redmi K80 Pro 与 OPPO Pad 4 Pro 尚未实机验证。`previews/` 中的图片是离屏渲染预览。

## 节气精度

节气日期由太阳视黄经的近似计算得出，并转换为北京时间日期。该算法适合日历界面展示，仍未逐年与专业天文历书数据全面校准，交节日期边界可能存在误差。
