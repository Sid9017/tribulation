# Tribulation

可在废弃修仙山门走动的 3D 掌机 Demo。固定斜俯视镜头跟随一名剑修。台边矮墙、石坛、钟架和廊屋有碰撞，角色可以沿边滑动。场景使用原创模型和纹理。

## 运行

在 macOS 安装 Rust、CMake 和 Xcode 命令行工具，运行 `cargo run --release --locked`。`-- --lite` 使用掌机的 480×360 场景和 30 FPS 帧率上限。

| 操作 | Mac 键盘 | R36S / 手柄 |
| --- | --- | --- |
| 移动 | WASD 或方向键 | 左摇杆或十字键 |
| 暂停 / 继续 | Esc，暂停时也可按 Enter 或 Backspace | Start，暂停时也可按 A 或 B |
| 帧率、分辨率与几何统计 | F3 | Select |
| 退出 | 关闭窗口 | Gizlet OS 的 FN |

## R36S 安装包

安装 Rust 的 `aarch64-unknown-linux-gnu` 目标、Zig 和 Python 3.11+。将 `GIZLET_RAYLIB_LIB` 指向 Gizlet OS runtime 1 的 raylib 目录，其中应有指向真实 `libraylib.so.600` 的 `libraylib.so`。

```sh
GIZLET_RAYLIB_LIB=/absolute/path/to/runtime/lib ./scripts/package.sh
```

安装、按键验收和性能回放见 [R36S 真机测试](docs/r36s-testing.md)。

首版设为 30 FPS。场景以 480×360 绘制，界面使用 640×480 坐标。静态场景按材质合批，暖光预先写进顶点色。OpenGL ES 3.0 着色器用视角相关的反射和石纹表现湿地，按高度和距离混合崖谷雾，角色受光方向随转身而变化。灯笼光晕合为一个绘制调用。遇到不支持的离屏缓冲时会自动按屏幕分辨率绘制。行走模拟以 60 Hz 更新，镜头使用插值后的人物位置。掌机用 evdev 读取按键和摇杆。

`game.rs` 持有移动和碰撞状态，`scene.rs` 负责绘制，`input.rs` 与 `evdev.rs` 负责键盘和手柄适配。实现和 ARM64 打包方式参考 Overeaten，地面、石墙、木板与屋瓦纹理由 ImageGen 生成。
