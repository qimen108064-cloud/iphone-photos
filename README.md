# iphone_photos

在 Linux 上用 USB 把 iPhone 的照片和影片複製到電腦，並自動把 HEIC 轉成 JPEG。

不用 iTunes、不用 iCloud，插上線、跑一個指令就好。

## 功能

- 透過 USB 讀取 iPhone 相機膠卷（`DCIM`），複製到 `~/Pictures/iPhone`
- **只複製新檔**：重跑不會重複、不會覆蓋，中途斷線重跑即可續傳
- **HEIC 自動轉 JPEG**：原尺寸、依拍攝方向轉正，同名 `.jpg` 放在原檔旁邊，HEIC 原檔保留
- 轉出的 JPEG 檔案時間與原檔相同，相簿依時間排序不會亂
- 第一次連線會提示在 iPhone 上按「信任」

## 需求

Ubuntu / Linux Mint 等 Debian 系發行版：

```bash
sudo apt install libimobiledevice-utils ifuse usbmuxd rsync heif-thumbnailer ffmpeg
```

| 工具 | 用途 |
| --- | --- |
| `idevicepair`（libimobiledevice） | 確認 iPhone 已配對信任 |
| `ifuse` | 把 iPhone 相片區掛載成資料夾 |
| `rsync` | 增量複製 |
| `heif-thumbnailer`（libheif） | 以原尺寸解碼 HEIC |
| `ffmpeg` | 壓成 JPEG |

## 安裝

需要 [Rust](https://rustup.rs/)（edition 2024，Rust 1.85 以上）。

```bash
git clone https://github.com/qimen108064-cloud/iphone-photos.git
cd iphone-photos
cargo build --release
cp target/release/iphone_photos ~/.local/bin/
```

## 使用

1. iPhone 用 USB 接上電腦並**解鎖**
2. 執行：

```bash
iphone_photos                 # 複製到 ~/Pictures/iPhone
iphone_photos /path/to/dir    # 複製到指定資料夾
```

輸出範例：

```
複製 ~/.cache/iphone_mnt/DCIM/ → ~/Pictures/iPhone/
...
HEIC 轉 JPEG：新轉 9 張，失敗 0 張
完成，照片在 ~/Pictures/iPhone
```

### 做成桌面按鈕（選用）

建立 `~/.local/share/applications/iphone-photos.desktop`：

```ini
[Desktop Entry]
Type=Application
Name=iPhone 照片
Exec=sh -c "$HOME/.local/bin/iphone_photos; xdg-open $HOME/Pictures/iPhone; read -p '按 Enter 關閉' x"
Icon=multimedia-photo-manager
Terminal=true
Categories=Utility;
```

之後可以從應用程式選單找到，或釘到工作列。

## 已知限制

- **只拿得到存在手機本機的原檔**。若 iPhone 開了「設定 → 照片 → 最佳化 iPhone 儲存空間」，原檔在 iCloud，USB 讀不到；改成「下載並保留原件」等下載完再跑。
- **部分人像模式照片轉不了**：libheif 1.17（Ubuntu 24.04 內建版本）讀到附帶深度圖的檔案會報 `Non-existing depth image referenced`。這類照片只保留 HEIC 原檔。
- **JPEG 不含 EXIF**：拍攝日期、GPS 等資訊不會帶到 JPEG，需要時請看 HEIC 原檔。

## 授權

[MIT](LICENSE)
