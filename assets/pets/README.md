# 桌宠矢量资产目录 (`assets/pets`)

本目录存放所有桌面宠物的独立矢量资产文件，同时驱动 **Kobo 墨水屏端 (`src/pets.rs`)** 与 **网页模拟器 (`docs/pets.js` / `docs/index.html`)**，实现单源管理。

## 目录结构

- `manifest.json`：定义启用顺序与默认宠物 ID：
  ```json
  {
    "default": "ox",
    "pets": ["ox", "cat", "capybara"]
  }
  ```
- `<id>.json`：单个桌宠的完整定义（如 `ox.json`、`cat.json`、`capybara.json`）。

## 坐标系与颜色规范

- **坐标系**：以宠物中心 `(0, 0)` 为原点：
  - 脚底/地面基准约在 `y = +76 ~ +78`（地面条在 `+84`）
  - 头部安全上边界约到 `y = -98`
  - 握槌手部默认锚点 `"hand": [56.0, 22.0]`（朝右连接木鱼槌）
- **状态过滤 (`when`)**：
  - `"always"`（默认）：常驻绘制
  - `"idle"`：仅未敲击时绘制（例如睁眼）
  - `"knock"`：仅敲击瞬间绘制（例如笑眼/闭眼）
- **墨水屏灰阶色板 (`fill` / `stroke`)**：
  - `"paper"`：纯白 `#ffffff`
  - `"surface"`：浅灰 `#f2f2f2`
  - `"surface_key"`：按键灰 `#dadada`
  - `"ink"`：纯黑 `#000000`
  - `"ink_sub"`：深灰 `#282828`
  - `"ink_muted"`：中灰 `#8c8c8c`
  - `"none"`：不填充 / 不描边
- **支持图元 (`type`)**：
  - `round_rect`: `x, y, w, h, r`
  - `circle`: `cx, cy, r`
  - `ellipse`: `cx, cy, rx, ry`
  - `line`: `x1, y1, x2, y2`
  - `polygon`: `points: [[x, y], ...]`
  - `path`: `d`（支持标准 SVG 路径指令 `M/m, L/l, H/h, V/v, C/c, Q/q, Z/z`）

## 如何新增或修改桌宠

1. 新增或编辑 `assets/pets/<id>.json`，并在 `assets/pets/manifest.json` 的 `"pets"` 数组中添加/调整 `<id>`。
2. 同步更新网页端资产包：
   ```bash
   python scripts/sync_pets.py
   ```
3. 重新编译/运行测试验证效果：
   ```bash
   cargo test
   ```
