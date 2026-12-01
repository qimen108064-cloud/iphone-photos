// iphone_photos：把 USB 接上的 iPhone 照片／影片複製到電腦。
// 用法：iphone_photos [目的資料夾]   預設 ~/Pictures/iPhone
// 只複製新檔（--ignore-existing），重跑不會重複、不會覆蓋。
// 複製完把 HEIC 轉成同名 .jpg 放在旁邊，原檔保留。
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn run(cmd: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(cmd)
        .args(args)
        .status()
        .map_err(|e| format!("無法執行 {cmd}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{cmd} 失敗（{status}）"))
    }
}

fn copy_photos() -> Result<PathBuf, String> {
    let home = env::var("HOME").map_err(|e| format!("HOME 未設定: {e}"))?;
    let dest = match env::args().nth(1) {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from(&home).join("Pictures/iPhone"),
    };
    let mnt = PathBuf::from(&home).join(".cache/iphone_mnt");
    let mnt_s = mnt.to_string_lossy().into_owned();

    // 1. 確認 iPhone 已接上並信任這台電腦
    if run("idevicepair", &["validate"]).is_err() {
        if let Err(e) = run("idevicepair", &["pair"]) {
            eprintln!("{e}");
        }
        return Err("iPhone 未配對：解鎖 iPhone，在「要信任這部電腦嗎？」按「信任」，再重跑一次。".into());
    }

    // 2. 掛載 iPhone 的相片區
    fs::create_dir_all(&mnt).map_err(|e| format!("建立掛載點失敗: {e}"))?;
    fs::create_dir_all(&dest).map_err(|e| format!("建立目的資料夾失敗: {e}"))?;
    if run("fusermount", &["-uq", &mnt_s]).is_ok() {
        println!("已清掉上次殘留的掛載");
    }
    run("ifuse", &[&mnt_s]).map_err(|e| format!("掛載失敗（iPhone 要解鎖）: {e}"))?;

    // 3. 複製 DCIM（只拷新檔）
    let src = format!("{mnt_s}/DCIM/");
    let dest_s = format!("{}/", dest.display());
    println!("複製 {src} → {dest_s}");
    let copied = run(
        "rsync",
        &["-rt", "--ignore-existing", "--info=progress2,stats1", &src, &dest_s],
    );

    // 4. 卸載
    if let Err(e) = run("fusermount", &["-u", &mnt_s]) {
        eprintln!("卸載警告: {e}");
    }

    copied.map_err(|e| format!("複製中斷（鎖屏或拔線），重跑即可續傳: {e}"))?;

    // 5. HEIC 轉 JPEG（原檔保留；已有同名 .jpg 就跳過）
    let mut heics = Vec::new();
    collect_heic(&dest, &mut heics)?;
    let (mut done, mut failed) = (0u32, 0u32);
    for heic in &heics {
        let jpg = heic.with_extension("jpg");
        if jpg.exists() {
            continue;
        }
        match heic_to_jpg(heic, &jpg) {
            Ok(()) => done += 1,
            Err(e) => {
                failed += 1;
                eprintln!("轉檔失敗 {}: {e}", heic.display());
            }
        }
    }
    println!("HEIC 轉 JPEG：新轉 {done} 張，失敗 {failed} 張");
    Ok(dest)
}

fn collect_heic(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("讀資料夾失敗 {}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| format!("讀資料夾失敗: {e}"))?.path();
        if path.is_dir() {
            collect_heic(&path, out)?;
        } else if path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("heic"))
        {
            out.push(path);
        }
    }
    Ok(())
}

// heif-thumbnailer -p 以原圖原尺寸解碼（已依拍攝方向轉正）→ 暫存 PNG → ffmpeg 壓成 JPEG
fn heic_to_jpg(heic: &Path, jpg: &Path) -> Result<(), String> {
    let tmp = jpg.with_extension("tmp.png");
    let tmp_s = tmp.to_string_lossy().into_owned();
    let result = run(
        "heif-thumbnailer",
        &["-p", "-s", "100000", &heic.to_string_lossy(), &tmp_s],
    )
    .and_then(|()| {
        run(
            "ffmpeg",
            &["-hide_banner", "-loglevel", "error", "-y", "-i", &tmp_s, "-q:v", "2", &jpg.to_string_lossy()],
        )
    });
    if let Err(e) = fs::remove_file(&tmp)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        eprintln!("刪暫存檔失敗 {tmp_s}: {e}");
    }
    result?;
    // 讓 JPEG 的修改時間跟原檔一樣，相簿才會照拍攝順序排
    let mtime = fs::metadata(heic)
        .and_then(|m| m.modified())
        .map_err(|e| format!("讀原檔時間失敗: {e}"))?;
    fs::File::options()
        .write(true)
        .open(jpg)
        .and_then(|f| f.set_modified(mtime))
        .map_err(|e| format!("設定時間失敗: {e}"))
}

fn main() -> ExitCode {
    match copy_photos() {
        Ok(dest) => {
            println!("完成，照片在 {}", dest.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
