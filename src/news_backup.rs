//! ニュースバックアップ閲覧 / News backup viewer (JA/EN, 30 countries, year/month/day).
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::PathBuf;

const DATA_DIR: &str = "/root/news-backup/data";
const WORK_DIR: &str = "/root/news-articles-work";
/// Read-only clone of open-english-news-archive (updated hourly by cron).
const ARCHIVE_DIR: &str = "/root/news-archive-view/news";
const VIEWER: &str = "https://aon-co-jp.github.io/open-english-news-archive/";
const PER_PAGE: usize = 200;
const FIRST_YEAR: u32 = 1995;

const COUNTRIES: [(&str, &str); 30] = [
    ("Japan", "日本"),
    ("Afghanistan", "アフガニスタン"),
    ("Austria", "オーストリア"),
    ("Brazil", "ブラジル"),
    ("Cambodia", "カンボジア"),
    ("China", "中国"),
    ("Egypt", "エジプト"),
    ("France", "フランス"),
    ("Germany", "ドイツ"),
    ("India", "インド"),
    ("Iran", "イラン"),
    ("Israel", "イスラエル"),
    ("Italy", "イタリア"),
    ("Malaysia", "マレーシア"),
    ("Myanmar", "ミャンマー"),
    ("Netherlands", "オランダ"),
    ("Philippines", "フィリピン"),
    ("Poland", "ポーランド"),
    ("Russia", "ロシア"),
    ("South-Africa", "南アフリカ"),
    ("South-Korea", "韓国"),
    ("Spain", "スペイン"),
    ("Switzerland", "スイス"),
    ("Taiwan", "台湾"),
    ("Tajikistan", "タジキスタン"),
    ("Thailand", "タイ"),
    ("Ukraine", "ウクライナ"),
    ("United-Kingdom", "イギリス"),
    ("United-States", "アメリカ"),
    ("Vietnam", "ベトナム"),
];

const NATIVE: [&str; 30] = [
    "日本",
    "افغانستان",
    "Österreich",
    "Brasil",
    "កម្ពុជា",
    "中国",
    "مصر",
    "France",
    "Deutschland",
    "भारत",
    "ایران",
    "ישראל",
    "Italia",
    "Malaysia",
    "မြန်မာ",
    "Nederland",
    "Pilipinas",
    "Polska",
    "Россия",
    "South Africa",
    "한국",
    "España",
    "Schweiz",
    "臺灣",
    "Тоҷикистон",
    "ประเทศไทย",
    "Україна",
    "United Kingdom",
    "United States",
    "Việt Nam",
];

/// "English / 日本語 / native", without repeating identical names.
fn tri_name(folder: &str) -> Option<String> {
    let i = COUNTRIES.iter().position(|x| x.0 == folder)?;
    let mut parts = vec![folder.replace('-', " "), COUNTRIES[i].1.to_string()];
    if !parts.iter().any(|p| p == NATIVE[i]) {
        parts.push(NATIVE[i].to_string());
    }
    Some(parts.join(" / "))
}

struct Item {
    date: String,
    group: String,
    title: String,
    url: String,
    source: String,
}

fn dirs() -> Vec<PathBuf> {
    let mut v = vec![PathBuf::from(DATA_DIR)];
    for sub in [
        "open-english-news-archive",
        "open-english-news-snippets-archive",
    ] {
        v.push(PathBuf::from(WORK_DIR).join(sub).join("articles"));
    }
    v
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn local_dates() -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for d in dirs() {
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if let Some(s) = name.strip_suffix(".jsonl") {
                if s.len() == 10 && s.bytes().all(|b| b == b'-' || b.is_ascii_digit()) {
                    set.insert(s.to_string());
                }
            }
        }
    }
    set
}

fn latest_archive_month() -> Option<String> {
    let mut best: Option<String> = None;
    for (folder, _) in COUNTRIES {
        for e in fs::read_dir(PathBuf::from(ARCHIVE_DIR).join(folder))
            .into_iter()
            .flatten()
            .flatten()
        {
            let name = e.file_name().to_string_lossy().into_owned();
            if let Some(s) = name.strip_suffix(".md") {
                if s.len() == 7
                    && s.is_ascii()
                    && digits(&s[..4])
                    && &s[4..5] == "-"
                    && digits(&s[5..])
                    && (1..=12).contains(&s[5..].parse::<u32>().unwrap_or(0))
                    && best.as_deref().map_or(true, |b| s > b)
                {
                    best = Some(s.to_string());
                }
            }
        }
    }
    best
}

/// Local groups look like "South Korea (Japanese)"; map to the folder name.
fn folder_of(group: &str) -> String {
    group
        .split(" (")
        .next()
        .unwrap_or(group)
        .trim()
        .replace(' ', "-")
}

fn load_local(date: &str, country: &str, seen: &mut HashSet<String>, out: &mut Vec<Item>) {
    for d in dirs() {
        let Ok(text) = fs::read_to_string(d.join(format!("{date}.jsonl"))) else {
            continue;
        };
        parse_rows(&text, date, country, seen, out);
    }
}

fn parse_rows(
    text: &str,
    date: &str,
    country: &str,
    seen: &mut HashSet<String>,
    out: &mut Vec<Item>,
) {
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let url = s("url");
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            continue;
        }
        let mut group = s("country");
        if group.is_empty() {
            group = s("lang");
        }
        if !country.is_empty() && folder_of(&group) != country {
            continue;
        }
        if seen.insert(url.clone()) {
            out.push(Item {
                date: date.to_string(),
                group,
                title: s("title"),
                url,
                source: s("source"),
            });
        }
    }
}

/// Lines of the monthly page: `- YYYY-MM-DD [title](url) ...`
fn load_archive(
    folder: &str,
    month: &str,
    day: &str,
    seen: &mut HashSet<String>,
    out: &mut Vec<Item>,
) {
    let path = PathBuf::from(ARCHIVE_DIR)
        .join(folder)
        .join(format!("{month}.md"));
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("- ") else {
            continue;
        };
        let Some((date, rest)) = rest.split_once(" [") else {
            continue;
        };
        if date.len() != 10 || !date.starts_with(month) || (!day.is_empty() && !date.ends_with(day))
        {
            continue;
        }
        let Some(p) = rest.rfind("](http") else {
            continue;
        };
        let title = &rest[..p];
        let tail = &rest[p + 2..];
        let Some(end) = tail.find(')') else { continue };
        let url = tail[..end].to_string();
        if !url.starts_with("http://") && !url.starts_with("https://") {
            continue;
        }
        if seen.insert(url.clone()) {
            out.push(Item {
                date: date.to_string(),
                group: folder.to_string(),
                title: title.to_string(),
                url,
                source: tail[end + 1..]
                    .trim_matches(|c: char| " -—–｜|()（）*_".contains(c))
                    .to_string(),
            });
        }
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                match std::str::from_utf8(&b[i + 1..i + 3])
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
                {
                    Some(c) => {
                        out.push(c);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn days_in(y: u32, m: u32) -> u32 {
    match m {
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub fn page(query: &str) -> String {
    let (mut l, mut c, mut y, mut m, mut d, mut date, mut q) = (
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    );
    let mut page = 1usize;
    for (k, v) in query.split('&').filter_map(|p| p.split_once('=')) {
        let v = decode(v);
        match k {
            "l" => l = v,
            "c" | "country" => c = v,
            "y" => y = v,
            "m" => m = v,
            "d" => d = v,
            "date" => date = v,
            "q" => q = v,
            "page" => page = v.parse().unwrap_or(1),
            _ => {}
        }
    }
    let en = l == "en";
    let lang = if en { "en" } else { "ja" };
    let t = |ja: &'static str, e: &'static str| if en { e } else { ja };
    let country = COUNTRIES
        .iter()
        .map(|x| x.0)
        .find(|f| *f == folder_of(&c))
        .unwrap_or("");
    let name_of = tri_name;

    let locals = local_dates();
    let latest = locals
        .iter()
        .next_back()
        .map(|s| s[..7].to_string())
        .into_iter()
        .chain(latest_archive_month())
        .max()
        .unwrap_or_else(|| format!("{FIRST_YEAR}-01"));
    let max_year: u32 = latest[..4].parse().unwrap_or(FIRST_YEAR);

    // Old links: ?date=YYYY-MM or YYYY-MM-DD
    if y.is_empty() && date.len() >= 7 && date.is_char_boundary(4) {
        let mut p = date.split('-');
        y = p.next().unwrap_or("").to_string();
        m = p.next().unwrap_or("").to_string();
        d = p.next().unwrap_or("").to_string();
    }
    let year: u32 = y
        .parse()
        .ok()
        .filter(|v| (FIRST_YEAR..=max_year).contains(v))
        .unwrap_or(max_year);
    let month: u32 = m
        .parse()
        .ok()
        .filter(|v| (1..=12).contains(v))
        .unwrap_or_else(|| {
            if year == max_year {
                latest[5..7].parse().unwrap_or(1)
            } else {
                1
            }
        });
    let day: u32 = if digits(&d) {
        d.parse()
            .ok()
            .filter(|v| (1..=days_in(year, month)).contains(v))
            .unwrap_or(0)
    } else {
        0
    };
    let ym = format!("{year:04}-{month:02}");
    let dd = if day == 0 {
        String::new()
    } else {
        format!("-{day:02}")
    };

    let mut seen = HashSet::new();
    let mut items = Vec::new();
    for date in locals
        .iter()
        .filter(|s| s.starts_with(&ym) && s.ends_with(&dd))
    {
        load_local(date, country, &mut seen, &mut items);
    }
    for (folder, _) in COUNTRIES
        .iter()
        .filter(|x| country.is_empty() || x.0 == country)
    {
        load_archive(folder, &ym, &dd, &mut seen, &mut items);
    }
    if !q.is_empty() {
        let n = q.to_lowercase();
        items.retain(|i| {
            i.title.to_lowercase().contains(&n) || i.source.to_lowercase().contains(&n)
        });
    }
    items.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.group.cmp(&b.group)));
    let total = items.len();
    let pages = total.div_ceil(PER_PAGE).max(1);
    let page = page.clamp(1, pages);

    let link = |lang: &str, y: u32, m: u32, d: u32, p: usize| {
        let mut s = format!("/news-backup?l={lang}&amp;c={country}&amp;y={y}&amp;m={m}");
        if d > 0 {
            s += &format!("&amp;d={d}");
        }
        if !q.is_empty() {
            s += &format!("&amp;q={}", encode(&q));
        }
        if p > 1 {
            s += &format!("&amp;page={p}");
        }
        s
    };
    let opt = |v: String, label: String, sel: bool| {
        format!(
            "<option value=\"{v}\"{}>{label}</option>",
            if sel { " selected" } else { "" }
        )
    };

    let title = t("ニュースバックアップ閲覧", "News Backup Viewer");
    let mut h = format!(
        "<!doctype html><html lang=\"{lang}\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{title}</title><style>\
body{{font-family:sans-serif;max-width:60em;margin:0 auto;padding:1em;line-height:1.6}}\
select,input,button{{font-size:1em;padding:.3em;margin:.2em}}li{{margin:.4em 0}}small{{color:#666}}\
.days a{{display:inline-block;min-width:2em;text-align:center}}</style></head><body>\
<p><a href=\"{}\">日本語</a> ｜ <a href=\"{}\">English</a> ｜ <a href=\"/\">{}</a></p><h1>{title}</h1><p><small>{}</small></p>",
        link("ja", year, month, day, 1),
        link("en", year, month, day, 1),
        t("トップへ", "Home"),
        t(
            "勉強のために引用・転載させて頂き、バックアップさせて頂きました。各記事の権利は配信元にあります。",
            "Excerpts are quoted and backed up for study purposes. All rights belong to the original publishers."
        ),
    );

    h += &format!("<form method=\"get\" action=\"/news-backup\"><input type=\"hidden\" name=\"l\" value=\"{lang}\">");
    h += &format!("<label>{} <select name=\"c\">", t("国", "Country"));
    h += &opt(
        String::new(),
        t("すべての国", "All countries").to_string(),
        country.is_empty(),
    );
    for (folder, _) in COUNTRIES {
        h += &opt(
            folder.to_string(),
            name_of(folder).unwrap_or_default(),
            folder == country,
        );
    }
    h += &format!(
        "</select></label><label>{} <select name=\"y\">",
        t("年", "Year")
    );
    for v in (FIRST_YEAR..=max_year).rev() {
        h += &opt(v.to_string(), v.to_string(), v == year);
    }
    h += &format!(
        "</select></label><label>{} <select name=\"m\">",
        t("月", "Month")
    );
    for v in 1..=12 {
        h += &opt(v.to_string(), v.to_string(), v == month);
    }
    h += &format!(
        "</select></label><label>{} <select name=\"d\">",
        t("日", "Day")
    );
    h += &opt(String::new(), t("すべて", "All").to_string(), day == 0);
    for v in 1..=days_in(year, month) {
        h += &opt(v.to_string(), v.to_string(), v == day);
    }
    h += &format!(
        "</select></label> <input name=\"q\" value=\"{}\" placeholder=\"{}\"><button>{}</button></form><p class=\"days\">",
        esc(&q),
        t("キーワード", "Keyword"),
        t("表示", "Show")
    );
    for v in 1..=days_in(year, month) {
        if v == day {
            h += &format!("<b>{v}</b> ");
        } else {
            h += &format!("<a href=\"{}\">{v}</a> ", link(lang, year, month, v, 1));
        }
    }

    let shown = if day == 0 {
        ym.clone()
    } else {
        format!("{ym}{dd}")
    };
    let cname = name_of(country).unwrap_or_else(|| t("すべての国", "All countries").to_string());
    h += &format!(
        "</p><h2>{shown} {cname} — {total}{}</h2>",
        t("件", " articles")
    );
    if total == 0 {
        h += &format!(
            "<p>{}</p>",
            t(
                "この条件のバックアップはまだありません。1995年からの過去分は順次取得中です(2000年より前は記事が少なめです)。",
                "No backup for this selection yet. Past news since 1995 is still being collected (articles are sparse before 2000)."
            )
        );
    }
    h += "<ul>";
    for i in items.iter().skip((page - 1) * PER_PAGE).take(PER_PAGE) {
        let group = name_of(&folder_of(&i.group)).unwrap_or_else(|| i.group.clone());
        h += &format!(
            "<li><small>{} [{}]</small> <a href=\"{}\" rel=\"noopener nofollow\" target=\"_blank\">{}</a> <small>{}</small> <small>({}: <a href=\"https://web.archive.org/web/2/{}\" rel=\"noopener nofollow\" target=\"_blank\">{}</a> · <a href=\"https://www.google.com/search?q={}\" rel=\"noopener nofollow\" target=\"_blank\">{}</a>)</small></li>",
            esc(&i.date),
            esc(&group),
            esc(&i.url),
            esc(&i.title),
            esc(&i.source),
            t("開けないとき", "If the link is broken"),
            esc(&i.url),
            t("保存版", "Archived copy"),
            encode(&i.title),
            t("見出しで検索", "Search the headline")
        );
    }
    h += "</ul><p>";
    if page > 1 {
        h += &format!(
            "<a href=\"{}\">← {}</a> ",
            link(lang, year, month, day, page - 1),
            t("前へ", "Prev")
        );
    }
    h += &format!("{page} / {pages}");
    if page < pages {
        h += &format!(
            " <a href=\"{}\">{} →</a>",
            link(lang, year, month, day, page + 1),
            t("次へ", "Next")
        );
    }
    let mut viewer = format!("{VIEWER}?l={lang}");
    if !country.is_empty() {
        viewer += &format!("&amp;c={country}");
    }
    if day > 0 {
        viewer += &format!("&amp;d={ym}{dd}");
    }
    h += &format!(
        "</p><p><a href=\"{viewer}\">{}</a></p></body></html>",
        t(
            "GitHubの過去ニュース閲覧ページ",
            "Past news viewer on GitHub"
        )
    );
    h
}

/// Read local archives on the blocking pool with bounded parallelism.
pub async fn render(query: &str) -> Result<String, u16> {
    static LIMIT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);
    if query.len() > 2048 {
        return Err(414);
    }
    let permit = LIMIT.try_acquire().map_err(|_| 503u16)?;
    let query = query.to_owned();
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        page(&query)
    })
    .await
    .map_err(|_| 500u16)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_rows_filter_deduplicate_and_escape() {
        let text = r#"{"url":"https://example.org/a","country":"Japan","title":"<article>"}
{"url":"https://example.org/a","country":"Japan"}
{"url":"https://example.org/b","country":"France"}
{"url":"javascript:invalid","country":"Japan"}
not-json"#;
        let mut rows = Vec::new();
        parse_rows(text, "2026-12-27", "Japan", &mut HashSet::new(), &mut rows);
        assert_eq!(rows.len(), 1);
        assert_eq!(esc(&rows[0].title), "&lt;article&gt;");
    }

    #[test]
    fn viewer_and_navigation() {
        assert_eq!(days_in(2024, 2), 29);
        assert_eq!(days_in(2100, 2), 28);
        let html = page("l=en&country=Japan&date=1995-02-05&q=%3Cscript%3E&page=9999999");
        assert!(html.contains("News Backup Viewer"));
        assert!(!html.contains("<script>"));
        assert!(html.contains("Japan") && html.contains("/news-backup"));
        assert!(page("l=ja").contains("ニュースバックアップ閲覧"));
    }
    #[tokio::test]
    async fn rejects_oversized_query() {
        assert_eq!(render(&"x".repeat(2049)).await, Err(414));
    }
}
