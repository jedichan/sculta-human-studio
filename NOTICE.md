# 来源与变更 · Provenance and changes

本记录对应 `0.4.7-human.1`，整理于 2026-12-15。  
This record covers `0.4.7-human.1`, prepared 2026-12-15.

## 程序 · Software

- [Sculta v0.4.7](https://github.com/wrong-nebula/sculta/tree/72f85d57e766fcaab7cf7d23e638c77cd653566a) — GPL-3.0-or-later. `dependencies.zip` 包含原版核心、语言模块、语法和许可。两个依赖清单从工作区继承改为独立版本声明。命令行和 MCP 入口经过修改，新增了共享人物引擎、浏览器工作台、导出和测试。  
  The archive contains the core, language module, grammar and license at the linked revision. The crate manifests specify the original workspace versions directly. The CLI and MCP entry points have been modified to share a character engine, browser workbench, export path and tests.
- [Three.js r180](https://github.com/mrdoob/three.js/tree/r180) — MIT. 前端使用本机模块、OrbitControls、GLTFLoader 和 BufferGeometryUtils。许可位于 `dependencies.zip` 中的 `three/LICENSE`。  
  The browser uses local modules, OrbitControls, GLTFLoader and BufferGeometryUtils. See `three/LICENSE` inside `dependencies.zip`.
- Rust 依赖的精确版本见 [Cargo.lock](Cargo.lock)。`dependencies.zip` 的 `vendor/` 目录中保留各包的上游清单、源码、校验文件与许可声明。  
  Rust dependency versions are pinned in [Cargo.lock](Cargo.lock). The `vendor/` directory in `dependencies.zip` includes their manifests, source, checksums and license notices.

## 数据 · Data

- [MPFB2 2.0.18](https://github.com/makehumancommunity/mpfb2/tree/0bf1118c5918b60c6f86c7ad7f05fa3cf1012613) · [资源许可 / Asset license](https://github.com/makehumancommunity/mpfb2/blob/0bf1118c5918b60c6f86c7ad7f05fa3cf1012613/LICENSE.ASSETS.md) · [资源包 / Asset packs](https://static.makehumancommunity.org/assets/assetpacks/index.html). 基础网格、骨架、权重和形变来自标为 CC0 的数据。各姿势、表情和口型取自 MakeHuman 官方 CC0 资源包。`shape-data.zip` 是供绑定和形变使用的预计算表。  
  The base mesh, skeletons, weights and targets use CC0 data. Poses, expressions and visemes come from MakeHuman CC0 packs. `shape-data.zip` stores precomputed binding and shape data.
- [Mesh2Motion assets](https://github.com/Mesh2Motion/mesh2motion-assets/tree/5f5b23426cca0de00093cd6ac81797cf95644278) · [Application](https://github.com/Mesh2Motion/mesh2motion-app/tree/342da14956893dab0d2a4687588c2ce09f423e01) · [逐个角色标注 / Character credits](https://github.com/Mesh2Motion/mesh2motion-app/blob/342da14956893dab0d2a4687588c2ce09f423e01/src/lib/RigConfig.ts). 公开版按上游标注筛选，保留 Mesh2Motion、Quaternius、Kenney.nl 和 elbolilloduro 的 CC0 人物。未打包 Bunny、Jay、Sintel 和 Sophia。动作数据已解压为自包含 GLB。  
  The public set retains characters attributed to Mesh2Motion, Quaternius, Kenney.nl and elbolilloduro and marked CC0. Bunny, Jay, Sintel and Sophia are excluded. Motion data has been decoded to standalone GLB.
- [catalog.json](catalog.json) 的 `sha256` 记录原文件，`sha256_bytes` 记录压缩包内条目解压后的实际数据。`file` 保留来源相对路径，`package` 和 `entry` 定位随附数据。  
  In [catalog.json](catalog.json), `sha256` identifies the upstream file and `sha256_bytes` identifies the packaged entry after extraction. `file` preserves the source-relative path. Use `package` and `entry` to find the bundled content.

程序、依赖与素材分别遵循各自许可。导入外部素材时请核实使用条件。  
Code, dependencies and assets retain their respective licenses. Check the terms of any additional assets you import.
