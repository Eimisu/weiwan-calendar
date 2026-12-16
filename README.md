# 未完日历

以 Rust 和 Slint 实现的中国节气日历，界面采用可透光的折射玻璃、动态选日光晕和十二个月各自的中式月份意象。启动时展示完整居中的人物封面，轻触即可进入日历。安卓启动器图标使用同一人物的居中头像。

## 设计与性能

- 手机竖屏采用单栏卡片，横屏或窗口足够宽时切换双栏。布局直接依据可用窗口尺寸，并提供 Redmi K80 Pro 与 OPPO Pad 4 Pro 尺寸的离屏预览。安卓系统栏、安全区和触控效果仍需实机验证。
- 玻璃折射使用 Rust 低分辨率采样；两张季节壁纸和十二幅月令 SVG 均在首次使用时缓存，避免触摸时重新绘制背景。
- 界面有约 150 ms 选中和触控反馈动画。日期文字位于玻璃层上方，确保清楚可读。
- 只标记中国二十四节气，不包含节日、纪念日或政治纪念日。
- 十二种月份意象为梅、灯、桃、雨、荷、蝉、竹、桂、雁、菊、霜、雪。

## 本地预览

```sh
cargo run --bin weiwan-calendar
```

`previews/app-cover.png` 与 `previews/app-cover-landscape.png` 是封面页的手机竖屏和横屏预览。使用 `cargo run --bin preview -- --cover` 与 `cargo run --bin preview -- --cover --phone-landscape` 更新。`previews/redmi-k80-pro.png`、`previews/redmi-k80-pro-landscape.png` 和 `previews/oppo-pad-4-pro.png` 是日历页的手机竖屏、手机横屏与平板横屏预览。使用 `cargo run --bin preview`、`cargo run --bin preview -- --phone-landscape` 与 `cargo run --bin preview -- --wide` 更新。使用 `python3 tools/sky.py` 可更新两张原创背景。

## Android

Rust/Slint Android NativeActivity 入口已配置，已生成 ARM64 测试 APK：`dist/weiwan-calendar-arm64-test.apk`。最低 Android 版本为 API 26，目标 API 为 34。该 APK 使用本机生成的 Android debug keystore 签名，适合本地安装测试，不适合作为正式发布签名。正式发布时应改用你自己的发布密钥。

Android 原生库按 16 KB ELF 页对齐方式链接，并静态链接 Skia 所需的 C++ 运行库。使用 Android NDK r30 或更新版本构建，可兼容采用 16 KB 内存页的 Android 设备。

界面文字优先通过 Android sans-serif 系统字体族渲染，并在 HyperOS 上额外将设备已有的 MiSans VF 与 MiSans L3 注册为应用字体回退。字体直接从系统分区读取，不复制到 APK。其他 Android 设备继续使用系统提供的 sans-serif 及其字体回退。

```sh
adb install -r dist/weiwan-calendar-arm64-test.apk
```

已在 Android 15 ARM64 模拟器上完成安装、冷启动和封面点击流程测试，包括 4 KB 与 16 KB 内存页镜像。Redmi K80 Pro 与 OPPO Pad 4 Pro 尚未实机验证。`previews/` 中的图片仍是离屏渲染预览。

## 节气精度

节气日期由太阳视黄经的近似计算得出，并转换为北京时间日期。该算法适合日历界面展示，仍未逐年与专业天文历书数据全面校准，交节日期边界可能存在误差。
