fn snapshot() -> String {
    let info = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    format_snapshot(&info)
}
fn format_snapshot(info: &str) -> String {
    let kb = |k: &str| -> u64 {
        info.lines()
            .find_map(|l| l.strip_prefix(k))
            .and_then(|v| v.split_whitespace().next())
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    };
    let (mut z_size, mut z_used, mut d_size, mut d_used) = (0u64, 0u64, 0u64, 0u64);
    let (mut orig, mut used_ram) = (0u64, 0u64);
    for l in std::fs::read_to_string("/proc/swaps")
        .unwrap_or_default()
        .lines()
        .skip(1)
    {
        let f: Vec<&str> = l.split_whitespace().collect();
        if f.len() < 4 {
            continue;
        }
        let size: u64 = f[2].parse().unwrap_or(0);
        let used: u64 = f[3].parse().unwrap_or(0);
        if let Some(dev) = f[0].strip_prefix("/dev/").filter(|d| d.starts_with("zram")) {
            z_size += size;
            z_used += used;
            let st =
                std::fs::read_to_string(format!("/sys/block/{dev}/mm_stat")).unwrap_or_default();
            let v: Vec<u64> = st
                .split_whitespace()
                .filter_map(|x| x.parse().ok())
                .collect();
            if v.len() > 2 {
                orig += v[0];
                used_ram += v[2];
            }
        } else {
            d_size += size;
            d_used += used;
        }
    }
    if kb("MemTotal:") == 0 {
        return String::new();
    }
    let mb = |k: u64| k / 1024;
    let ratio = if used_ram > 0 && orig > 1 << 20 {
        format!("{:.1}x", orig as f64 / used_ram as f64)
    } else {
        "-".to_string()
    };
    format!(
        "<div id=\"x3mem-status\" style=\"text-align:center;margin:8px auto;padding:8px;border:1px solid #999;border-radius:6px;max-width:760px;font-size:14px\">\
<b>x3mem メモリ状況 / Memory status</b><br>\
実メモリ RAM: {} MiB ／ 使用中 used: {} MiB ／ 利用可能 available: {} MiB<br>\
x3mem 圧縮スワップ zram: {} MiB（使用 used {} MiB、圧縮率 ratio {}）<br>\
ディスクスワップ disk swap: {} MiB（使用 used {} MiB）<br>\
</div>",
        mb(kb("MemTotal:")),
        mb(kb("MemTotal:").saturating_sub(kb("MemAvailable:"))),
        mb(kb("MemAvailable:")),
        mb(z_size),mb(z_used),ratio,mb(d_size),mb(d_used),
    )
}

const NEWS: &str = r#"<p id="news-backup-line" style="margin:0;padding:.45rem .8rem;text-align:center;font-weight:bold;">世界中のインターネットニュースのバックアップが閲覧出来ます。<br><span lang="en">You can browse backups of internet news from around the world.</span><br><a href="https://github.com/aon-co-jp/open-english-news-archive" target="_blank" rel="noopener noreferrer">https://github.com/aon-co-jp/open-english-news-archive</a> <a href="/news-backup">▶ 過去のニュースを読む / Read past news</a></p>"#;

pub fn panel() -> String {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static CACHE: Mutex<Option<(Instant, String)>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((time, html)) = &*cache {
        if time.elapsed() < Duration::from_secs(15) {
            return html.clone();
        }
    }
    let html = format!("{}{NEWS}", snapshot());
    *cache = Some((Instant::now(), html.clone()));
    html
}

#[test]
fn memory_and_news() {
    let html = format_snapshot("MemTotal: 4096 kB\nMemAvailable: 1024 kB\n");
    assert!(html.contains("x3mem-status") && html.contains("3 MiB"));
    assert!(format_snapshot("").is_empty());
    assert!(panel().contains("href=\"/news-backup\""));
}
