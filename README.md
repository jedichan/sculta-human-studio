# Sculta Human Studio · 人物工作台

在本机调整人物比例与五官，自动绑骨、绘制蒙皮权重、重定向动作，最后导出带动画的 GLB。浏览器和 MCP 客户端可以编辑同一个角色。

Shape a character, fit a skeleton, paint skin weights, retarget motion and export an animated GLB locally. A browser and an MCP client can edit the same character.

**[快速开始 · Quick start](#start)　[同步编辑 · MCP](#mcp)　[资源 · Assets](#assets)　[许可 · License](#license)**

| 功能 | What you can do |
| --- | --- |
| **捏人**　用 33 个滑块调节身高、比例和面部。通过 API 可使用 34 个控制字段和 951 个具名形变。 | **Shape**　Adjust height, proportions and facial features with 33 sliders. The API exposes 34 controls and 951 named shape targets. |
| **自动绑定**　选择 6 套骨架之一。在基础网格上使用原始权重，外部直立 A/T 姿势人形使用模板拟合。 | **Rig**　Choose from six presets. The base mesh uses authored weights. Upright external characters use A/T-pose template fitting. |
| **权重绘制**　按关节查看热力图，增加、减弱、替换、平滑或擦除权重。支持左右镜像、撤销与重做。 | **Paint**　Inspect a joint heatmap, add, subtract, set, smooth or erase influences. Mirror a stroke, undo or redo it. |
| **重定向**　预览 250 条动作、117 个 BVH 姿势和 15 段动捕。保留、缩放或移除根位移，检查关节匹配结果。 | **Retarget**　Preview 250 clips, 117 BVH poses and 15 captures. Check joint coverage and choose scaled, in-place or fixed-root motion. |
| **导出与复用**　导出蒙皮和动画，或保存一份可重放的 JSON 编辑步骤。 | **Reuse**　Export the skin and clips or save a replayable JSON recipe through MCP. |

<a id="start"></a>
## 快速开始 · Quick start

准备 Python 3.9 以上、当前稳定版 Rust 与 Cargo、本机链接器，以及支持 WebGL 2 的桌面浏览器。下载并解压本仓库，或执行下面的克隆命令。

Install Python 3.9+, stable Rust with Cargo, a native linker and a WebGL 2 desktop browser. Download and extract the repository, or clone it with the first two commands below.

```sh
git clone https://github.com/jedichan/sculta-human-studio.git
cd sculta-human-studio
python3 studio.py
```

如果 Python 命令是 `python`，请用 `python studio.py`。首次运行会验证数据包、离线编译两个程序并打开本机页面。如果浏览器没有自动打开，复制终端中的地址。运行期间保持终端开启。

If your interpreter is named `python`, run `python studio.py`. The first run verifies the archives, builds both binaries offline and opens a local page. If the browser stays closed, copy the URL from the terminal. Keep that terminal open.

| 第一次试用 | First session |
| --- | --- |
| 1. 选择「打开内置角色」载入已有骨架的 `model`。要自己调整体型，选「新建 MPFB」，调整后点「应用调整」和「绑定骨骼」。 | 1. Pick **Open character** for the rigged `model`. For a custom body, choose **New MPFB**, edit the sliders, then click **Apply** and **Bind rig**. |
| 2. 选择关节和「权重色」。绘制时左键拖动，右键旋转，滚轮缩放。 | 2. Pick a joint and **Weights**. In paint mode, drag to paint, right-drag to rotate and scroll to zoom. |
| 3. 搜索 `walk`，点「套用动作」和「播放」。退出前点「导出 GLB」。 | 3. Search for `walk`, click **Apply clip**, then **Play**. Use **Export GLB** before exiting. |

页首可切换中文和 English。切换会刷新页面，请先应用滑块修改。角色状态在本地进程内存中，进程结束后不会自动保存。

Use the header to switch between English and Chinese. Apply slider edits before switching languages because the page reloads. The local process holds the character in memory. Exiting does not save it.

### 构建与验证 · Build and verify

```sh
python3 studio.py prepare
python3 studio.py build
python3 studio.py test
python3 studio.py check
```

`prepare` 校验并展开资源，`build` 构建 CLI 与 MCP，`test` 运行 Rust 测试，`check` 检查 522 项资源和 49,500 条动画通道。脚本只使用 Python 标准库。编译完成后可直接使用 `target/release` 中的程序。

`prepare` verifies and expands the archives, `build` builds both binaries, `test` runs the Rust tests, and `check` checks 522 entries and 49,500 animation channels. The helper uses the Python standard library. After building, run the binaries in `target/release` directly.

```sh
./target/release/sculta human panel --open
./target/release/sculta human list walk
./target/release/sculta human run example.json
```

[示例](example.json)在内存中检查绑定、权重和动作匹配，不写人物文件。  
The [example](example.json) checks rigging, weights and motion coverage in memory without writing a character file.

<a id="mcp"></a>
## 同步编辑 · Shared MCP session

先建一个模型目录。用自己的绝对路径替换下方示例中的两个路径。`--root` 把文件读写限制在该目录中。使用独立服务名可以保留现有配置。

Create a models directory first. Replace both paths below with absolute paths. `--root` confines file access to that directory. A separate server name preserves an existing configuration.

```sh
codex mcp add sculta-human -- /absolute/path/to/target/release/sculta-mcp --root /absolute/path/to/models
```

在同一个 MCP 连接中用 `human` 调用 `{"action":"panel"}`，打开返回的本机链接。显示「MCP 同步编辑」后，两端共享已提交的编辑。单独执行 `studio.py` 会启动另一会话。

Call `human` with `{"action":"panel"}` on the same MCP connection and open the returned local URL. **MCP linked** means both sides see committed edits. A separate `studio.py` launch starts its own session.

| 工具 · Tool | 中文 | English |
| --- | --- | --- |
| `human` | 目录、载入、同步面板、撤销、配方和 GLB 导出 | Browse, open, link a panel, undo, save recipes and export GLB |
| `human_shape` | 新建或调整基础人体 | Create or edit a parametric base |
| `human_rig` | 自动绑定，支持手动指定关节位置 | Bind a rig with optional landmark overrides |
| `human_weights` | 按球形笔刷或顶点编号修改和检查权重 | Paint or inspect a sphere or vertex selection |
| `human_retarget` | 映射 GLB 或 BVH，`dry_run` 可先看匹配率 | Map GLB or BVH motion and preview coverage with `dry_run` |

原有 `eval`、`inspect`、`tx` 和 `export` 处理几何场景。带蒙皮的角色请用 `human` 的 `{"action":"export","path":"character.glb"}` 保存。  
The geometry scene retains `eval`, `inspect`, `tx` and `export`. Save a skinned character using `human` with `{"action":"export","path":"character.glb"}`.

<a id="assets"></a>
## 数据包与边界 · Assets and limits

| 数据包 · Archive | 中文 | English |
| --- | --- | --- |
| `characters.zip` | 26 个绑定角色和 1 个基础人体 | 26 rigged characters and one base mesh |
| `motion.zip` | 动作、姿势和原始动捕 | Clips, poses and raw motion captures |
| `rigs.zip` | 骨架、权重、表情和口型 | Skeletons, skin weights, expressions and visemes |
| `shape-data.zip` | 形变与绑定所需的索引和数值表 | Shape and binding tables with their index |
| `dependencies.zip` | 固定版本的引擎源码、浏览器模块和 Rust 依赖 | Pinned engine sources, browser modules and Rust dependencies |

[资源目录](catalog.json)中的 `package` 与 `entry` 指向压缩包内文件。每个资源都有独立内容校验值。  
In the [catalog](catalog.json), `package` and `entry` locate a file inside an archive. Every entry has a content checksum.

- 外部模型用自包含、未压缩的 GLB 或 OBJ。自动绑定需要直立、Y 轴向上、面向 +Z 的人形。每个顶点最多 4 个影响。  
  Use a standalone uncompressed GLB or OBJ. Auto-fitting expects an upright Y-up character facing +Z. Each vertex has up to four influences.
- 套用动作前完成捏人。导出的 GLB 保留当前形状和动画。再次调参请另存配方并保留其输入文件。  
  Finish shaping before applying motion. A GLB stores the current shape and clips. Keep a recipe and its input files for further parameter edits.
- 模板拟合后请检查手指、肩髋、脚底接触和穿插。关节匹配数量无法衡量动画质量。  
  Review fingers, shoulders, hips, foot contact and intersections after fitting. Joint coverage alone cannot measure animation quality.

<a id="license"></a>
## 许可与致谢 · License and credits

程序代码采用 [GPL-3.0-or-later](LICENSE)。公开目录仅选用了来源标为 CC0 的资源。依赖保留各自许可，详见 [来源记录](NOTICE.md)。  
The program is [GPL-3.0-or-later](LICENSE). The public catalog includes only assets marked CC0 at source. Dependencies retain their own licenses. See [notices](NOTICE.md).

感谢 [Sculta](https://github.com/wrong-nebula/sculta)、[MPFB2](https://github.com/makehumancommunity/mpfb2)、[Mesh2Motion](https://github.com/Mesh2Motion) 和 [Three.js](https://github.com/mrdoob/three.js) 的开发者与素材作者。这是独立维护的配套项目。  
Thanks to the developers and artists of Sculta, MPFB2, Mesh2Motion and Three.js. This companion project is independently maintained.
