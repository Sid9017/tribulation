# R36S 真机测试

本次验收覆盖 Tribulation v0.1.1 在装有 Gizlet OS 的 R36S 上的启动、操作、渲染和帧时间。

## 安装并启动

1. 让 Mac 和 R36S 连到同一网络。在掌机的「设置 → 网络」查看 IP，在「设置 → SSH」开启远程登录。如果还没配过 SSH，可以在该页设置 `root` 密码，或把 Mac 的 SSH 公钥加入启动卡 FAT 分区根目录的 `authorized_keys` 后重启。
2. 在 Mac 终端进入 `tribulation` 仓库根目录，确认 `dist/` 里有 v0.1.1 的 `.gzl`。如果只有新克隆的源码，先按 [README 的 R36S 打包步骤](../README.md#r36s-安装包)生成安装包。更新旧版前，在掌机上按 **FN** 回到启动器。
3. 把下方示例 IP 换成实际地址，然后在 Mac 终端运行。

```sh
R36S=root@192.168.1.123
PACKAGE=dist/io.gizlet.tribulation-0.1.1-aarch64-unknown-linux-gnu-lite.gzl

scp "$PACKAGE" "$R36S:/tmp/" &&
ssh "$R36S" "gizlet install /tmp/${PACKAGE##*/}" &&
ssh "$R36S" gizlet start io.gizlet.tribulation
```

安装后也可以在掌机启动器里选 **Tribulation / 天劫**，按 **A** 启动。如果 `gizlet start` 报屏幕上没有启动器，先回到启动器，或在掌机屏幕空闲时运行 `ssh "$R36S" gizlet run io.gizlet.tribulation`。

## 手动验收

| 项目 | 操作和预期结果 |
| --- | --- |
| 启动 | 进入山门后能看到角色、石坛和灯笼，镜头以固定斜俯视角跟随角色。 |
| 走动 | 用左摇杆和十字键各走一圈。方向与屏幕一致，松手后角色停止移动。 |
| 碰撞 | 贴着石坛、廊屋和边墙斜走。角色应被挡住或沿边滑动，避免穿过障碍。 |
| 按键 | **Start** 暂停，再按 **Start**、**A** 或 **B** 恢复。**Select** 开关统计，**FN** 退出回启动器。 |
| 渲染 | 统计里的 3D 分辨率应为 **480×360**，画面输出至 **640×480** 屏幕。绕灯笼和石坛走，观察湿石反射、崖谷雾、镜头顿挫和画面闪烁。 |
| 帧率 | 走动时观察是否接近 **30 FPS**。若明显掉帧，记下它出现的位置和触发动作。 |

## 30 秒回放

在启动器选择「电源 → 退出启动器」，让出屏幕。然后在 Mac 上运行下面的命令。回放会自行结束并打印统计，等它自然结束再退出。测试完可以重启掌机回到启动器。

```sh
ssh "$R36S" gizlet run io.gizlet.tribulation --walkthrough --seconds 30
```

复制最后一行，保留 `p50`、`p95`、`p99`、`scene`、`3D draws` 和 `triangles`。30 FPS 约等于 **33.3 ms/帧**。`p50` 持续偏高表示普遍偏慢。如果 `p50` 接近 33 ms、只有 `p99` 明显升高，则优先检查偶发卡顿。若游戏黑屏、帧率明显偏低或 `scene` 显示 `640x480`，一并记录终端警告和以下图形探针的输出。

```sh
ssh "$R36S" /data/device/runtime/1/bin/gizlet-run /data/device/runtime/1/bin/gizlet-gl-info
```

图形探针显示 `Mali-G31 (Panfrost)` 表示用 GPU。显示 `llvmpipe` 表示走了 CPU 软件渲染。上报结果时附上 Gizlet OS 版本、复现位置，以及按键是否正常。
