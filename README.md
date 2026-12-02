# Tribulation

可在废弃修仙山门走动、转身和施展御气动作的 3D 可玩原型。固定斜俯视镜头跟随一名正常成人比例的气宗弟子。摇杆方向连续映射到 360° 朝向，推幅控制速度；角色用两段式关节动画抬脚、屈膝、摆臂和停步。御气动作包含蓄势、推掌、气弹发射和收势，施法时站定。台边矮墙、石坛、钟架、廊屋和石碑有碰撞。

## 运行

本地 macOS 试玩包位于 `dist/Tribulation Qi Review.app`，双击即可运行。源码开发时，在 macOS 安装 Rust、CMake 和 Xcode 命令行工具，运行 `cargo run --release --locked`。`-- --lite` 使用掌机的 480×360 场景和 30 FPS 帧率上限。

| 操作 | Mac 键盘 | R36S / 手柄 |
| --- | --- | --- |
| 移动 | WASD 或方向键 | 左摇杆或十字键 |
| 御气动作 | Space 或 Enter | A |
| 缩放镜头 | 鼠标滚轮 | — |
| 暂停 / 继续 | Esc，暂停时也可按 Enter 或 Backspace | Start，暂停时也可按 A 或 B |
| 帧率、分辨率与几何统计 | F3 | Select |
| 退出 | 关闭窗口 | Gizlet OS 的 FN |

## R36S 安装包

安装 Rust 的 `aarch64-unknown-linux-gnu` 目标、Zig 和 Python 3.11+。将 `GIZLET_RAYLIB_LIB` 指向 Gizlet OS runtime 1 的 raylib 目录，其中应有指向真实 `libraylib.so.600` 的 `libraylib.so`。

```sh
GIZLET_RAYLIB_LIB=/absolute/path/to/runtime/lib ./scripts/package.sh
```

安装、按键验收和性能回放见 [R36S 真机测试](docs/r36s-testing.md)。

掌机版设为 30 FPS。场景以 480×360 绘制，界面使用 640×480 坐标。桌面版以 1280×960 绘制，目标为 60 FPS。静态场景按材质合批，暖光预先写进顶点色。OpenGL ES 3.0 着色器用视角相关的反射和石纹表现湿地，按高度和距离混合崖谷雾，角色受光方向随转身而变化。灯笼光晕合为一个绘制调用。遇到不支持的离屏缓冲时会自动按屏幕分辨率绘制。行走模拟以 60 Hz 更新，镜头使用插值后的人物位置。掌机用 evdev 读取按键和摇杆。

`game.rs` 持有移动和碰撞状态，`scene.rs` 负责绘制，`input.rs` 与 `evdev.rs` 负责键盘和手柄适配。实现和 ARM64 打包方式参考 Overeaten，地面、石墙、木板与屋瓦纹理由 ImageGen 生成。


## 气宗与暗黑场景评审

场景采用冷暗湿石、磨损建筑、暖色灯火和低处雾。屏幕四角以单独的渐暗后处理压低亮度，保留中央道路和角色的可读性。气宗角色使用实际的程序化 3D 网格与关节姿势计算；静态角色图仅作为设计参考，没有作为四向贴图替代连续转向。人物网格仍为第一版原型，尚未达到成品级角色资产的精细程度。

`src/animation.rs` 计算脚底、膝、肘、手腕与躯干的连续姿势。步态按实际移动距离推进，并匹配支撑脚与根节点的位移。`src/character.rs` 渲染分层衣袍、长发、玉环和气弹。`src/game.rs` 管理御气动作时间及一次性的气弹发射。没有敌人、伤害判定或完整战斗系统。

```sh
cargo test --locked
cargo fmt --all -- --check
cargo run --release --locked -- --animation-review --seconds 16
```

`--animation-review` 自动演示完整一圈转向、慢走、停步和两次御气动作。macOS 已安装 `ffmpeg` 时，可追加 `--record /absolute/path/qi-review.mp4` 保存实际游戏帧；追加 `--screenshot /absolute/path/frame.png` 保存最后画面。录屏为辅助评审选项，正常试玩不需要 ffmpeg。

三宗男女两版的战斗立绘与俯视参考图保存在 [角色设计预览](docs/character-design-v1/index.html)，包含最终提示词和素材校验清单。
