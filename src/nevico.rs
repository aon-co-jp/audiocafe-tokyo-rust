//! nevico.jp の配信(2026-12-02、ユーザー指示)。
//!
//! nevico.jp は audiocafe.tokyo と aruaru.tokyo の**融合**。
//! - トップ(`/`)は audiocafe.tokyo のトップ(**ロゴの文字だけ nevico.jp**)の後ろに、
//!   aruaru.tokyo のトップから **audiocafe.tokyo と重ならない部分だけ**を足す(`fuse_top`)。
//!   重なりの判定は、同じ YouTube 動画(動画ID)と、同じ文書(タグを除いた本文が既に出ている)。
//!   aruaru.tokyo の中での重複も除く。
//! - それ以外のパスは audiocafe.tokyo を先に探し、404 なら aruaru.tokyo から返す。
//! - 中身のコピーは持たず、毎回元のサイトのバックエンドから取る(トップだけ5分保存)。
//!   だから audiocafe.tokyo・aruaru.tokyo を変更すれば、nevico.jp にも**自動で反映される**。
//!
//! ロゴの置き換えは4か所だけ(本文中の `audiocafe.tokyo` の文字やリンクはそのまま):
//! - トップの見出し `<span class="logo">audiocafe.tokyo</span>`
//! - ロゴのキャンバス描画の文字 `var TEXT = 'audiocafe.tokyo';`(旧PHP版は `const TEXT = ...`)
//! - 帆船装飾の位置計算 `measureText('audiocafe')`(「.」の手前の幅)

use bytes::Bytes;
use hyper::StatusCode;
use open_runo_router::hyper_compat;
use std::collections::HashSet;

pub const LISTEN: &str = "127.0.0.1:4402";
const MAIN_BACKEND: &str = "http://127.0.0.1:4400";
const PHP_BACKEND: &str = "http://127.0.0.1:4401";
const ARUARU_BACKEND: &str = "http://127.0.0.1:4100";
const TOP_CACHE_SECS: u64 = 300;
pub const LOGO: &str = "nevico.jp";

/// HTML のロゴ部分だけを nevico.jp に置き換える。
pub fn swap_logo(html: &str) -> String {
    html.replace(
        r#"<span class="logo">audiocafe.tokyo</span>"#,
        &format!(r#"<span class="logo">{LOGO}</span>"#),
    )
    .replace("var TEXT = 'audiocafe.tokyo';", &format!("var TEXT = '{LOGO}';"))
    .replace("const TEXT = 'audiocafe.tokyo';", &format!("const TEXT = '{LOGO}';"))
    .replace("measureText('audiocafe')", "measureText('nevico')")
}

/// 転送先の URL を決める(audiocafe.tokyo の振り分けと同じ: `/index.php` は旧PHP、他は Rust 版)。
fn backend_url(path_and_query: &str) -> String {
    if let Some(rest) = path_and_query.strip_prefix("/index.php") {
        let rest = if rest.is_empty() || rest.starts_with('?') { format!("/{rest}") } else { rest.to_string() };
        format!("{PHP_BACKEND}{rest}")
    } else {
        format!("{MAIN_BACKEND}{path_and_query}")
    }
}

fn client() -> &'static reqwest::Client {
    static C: once_cell::sync::Lazy<reqwest::Client> = once_cell::sync::Lazy::new(|| {
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .expect("reqwest client")
    });
    &C
}

const HOP_HEADERS: &[&str] = &["content-length", "transfer-encoding", "connection", "keep-alive"];

struct Fetched {
    status: StatusCode,
    headers: reqwest::header::HeaderMap,
    body: Bytes,
}

fn is_html(h: &reqwest::header::HeaderMap) -> bool {
    h.get("content-type").and_then(|v| v.to_str().ok()).map(|ct| ct.starts_with("text/html")).unwrap_or(false)
}

async fn fetch(req_headers: &hyper::HeaderMap, head: bool, url: &str, host: &str) -> Result<Fetched, String> {
    let method = if head { reqwest::Method::HEAD } else { reqwest::Method::GET };
    let mut rb = client().request(method, url).header("host", host);
    for name in ["user-agent", "accept", "accept-language", "cookie", "if-none-match", "if-modified-since", "range"] {
        if let Some(v) = req_headers.get(name).and_then(|v| v.to_str().ok()) {
            rb = rb.header(name, v);
        }
    }
    let resp = rb.send().await.map_err(|e| e.to_string())?;
    let status = StatusCode::from_u16(resp.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let headers = resp.headers().clone();
    let body = resp.bytes().await.map_err(|e| e.to_string())?;
    Ok(Fetched { status, headers, body })
}

fn build(f: Fetched) -> hyper_compat::Response {
    let html = is_html(&f.headers);
    let mut builder = hyper::Response::builder().status(f.status);
    for (k, v) in &f.headers {
        let name = k.as_str();
        if HOP_HEADERS.contains(&name) || (html && (name == "etag" || name == "last-modified")) {
            continue;
        }
        if name == "location" {
            // 転送先が元のサイト自身なら nevico.jp に留める。
            if let Ok(s) = v.to_str() {
                let mut s = s.to_string();
                for from in ["https://audiocafe.tokyo", "http://audiocafe.tokyo", "https://aruaru.tokyo", "http://aruaru.tokyo"] {
                    s = s.replace(from, "https://nevico.jp");
                }
                builder = builder.header("location", s);
                continue;
            }
        }
        builder = builder.header(k.as_str(), v.as_bytes());
    }
    let body = if html {
        match std::str::from_utf8(&f.body) {
            Ok(s) => Bytes::from(swap_logo(s)),
            Err(_) => f.body,
        }
    } else {
        f.body
    };
    builder.body(hyper_compat::fixed_body(body)).unwrap_or_else(|_| bad_gateway())
}

fn bad_gateway() -> hyper_compat::Response {
    hyper_compat::html_response(StatusCode::BAD_GATEWAY, "Bad Gateway".to_string())
}

static TOP_CACHE: once_cell::sync::Lazy<tokio::sync::Mutex<Option<(std::time::Instant, String)>>> =
    once_cell::sync::Lazy::new(|| tokio::sync::Mutex::new(None));

async fn top(req: &hyper_compat::Request, head: bool) -> hyper_compat::Response {
    let mut cache = TOP_CACHE.lock().await;
    if let Some((at, html)) = cache.as_ref() {
        if at.elapsed().as_secs() < TOP_CACHE_SECS {
            return hyper_compat::html_response(StatusCode::OK, if head { String::new() } else { html.clone() });
        }
    }
    let h = req.headers();
    let (ac_url, ar_url) = (format!("{MAIN_BACKEND}/"), format!("{ARUARU_BACKEND}/"));
    let (ac, ar) = tokio::join!(fetch(h, false, &ac_url, "audiocafe.tokyo"), fetch(h, false, &ar_url, "aruaru.tokyo"));
    let ac = match ac {
        Ok(f) if f.status == StatusCode::OK => f,
        _ => return bad_gateway(),
    };
    let ac_html = String::from_utf8_lossy(&ac.body).into_owned();
    let fused = match ar {
        Ok(f) if f.status == StatusCode::OK => fuse_top(&ac_html, &String::from_utf8_lossy(&f.body)),
        _ => {
            tracing::warn!("nevico: aruaru.tokyo のトップが取れないため audiocafe.tokyo 側だけで返す");
            swap_logo(&ac_html)
        }
    };
    *cache = Some((std::time::Instant::now(), fused.clone()));
    hyper_compat::html_response(StatusCode::OK, if head { String::new() } else { fused })
}

async fn proxy(req: hyper_compat::Request) -> hyper_compat::Response {
    let head = req.method() == hyper::Method::HEAD;
    let pq = req.uri().path_and_query().map(|p| p.as_str().to_string()).unwrap_or_else(|| "/".into());
    if req.uri().path() == "/" && req.uri().query().is_none() {
        return top(&req, head).await;
    }
    let url = backend_url(&pq);
    let first = match fetch(req.headers(), head, &url, "audiocafe.tokyo").await {
        Ok(f) => f,
        Err(e) => {
            tracing::warn!("nevico: 転送に失敗 {url}: {e}");
            return bad_gateway();
        }
    };
    if first.status == StatusCode::NOT_FOUND && !pq.starts_with("/index.php") {
        // audiocafe.tokyo に無いものは aruaru.tokyo から。
        if let Ok(f) = fetch(req.headers(), head, &format!("{ARUARU_BACKEND}{pq}"), "aruaru.tokyo").await {
            if f.status != StatusCode::NOT_FOUND {
                return build(f);
            }
        }
    }
    build(first)
}

// ---------------------------------------------------------------------------
// 融合(重複の除去)
// ---------------------------------------------------------------------------

static YT_RE: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
    regex::Regex::new(r"(?:youtube(?:-nocookie)?\.com/(?:embed/|watch\?v=|shorts/|live/)|youtu\.be/|ytimg\.com/vi(?:_webp)?/)([A-Za-z0-9_-]{11})").unwrap()
});

fn video_ids(html: &str) -> HashSet<String> {
    YT_RE.captures_iter(html).map(|c| c[1].to_string()).collect()
}

/// タグ・script・style・コメントを除き、空白を詰めた本文(重複の判定用)。
fn plain_text(html: &str) -> String {
    static RAW: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
        regex::Regex::new(r"(?is)<script\b.*?</script\s*>|<style\b.*?</style\s*>|<!--.*?-->").unwrap()
    });
    static TAG: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| regex::Regex::new(r"(?s)<[^>]*>").unwrap());
    let s = RAW.replace_all(html, " ");
    let s = TAG.replace_all(&s, " ");
    let s = html_escape::decode_html_entities(&s);
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

const VOID: &[&str] = &["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"];

/// `html` の直下の要素・テキストを (開始, 終了) の範囲で返す(壊れたHTMLにも寛容)。
fn children(html: &str) -> Vec<(usize, usize)> {
    let b = html.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let mut depth: Vec<String> = Vec::new();
    let mut start = 0;
    let mut text_start: Option<usize> = None;
    while i < b.len() {
        if b[i] != b'<' {
            if depth.is_empty() && text_start.is_none() {
                text_start = Some(i);
            }
            i += 1;
            continue;
        }
        if html[i..].starts_with("<!--") {
            let e = html[i..].find("-->").map(|p| i + p + 3).unwrap_or(b.len());
            if depth.is_empty() {
                if let Some(t) = text_start.take() {
                    out.push((t, i));
                }
                out.push((i, e));
            }
            i = e;
            continue;
        }
        let close = html[i..].find('>').map(|p| i + p + 1).unwrap_or(b.len());
        let tag = &html[i + 1..close.saturating_sub(1).max(i + 1)];
        let is_end = tag.starts_with('/');
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect::<String>()
            .to_ascii_lowercase();
        if name.is_empty() {
            // `a<b` のような裸の `<` は文字として扱う。
            if depth.is_empty() && text_start.is_none() {
                text_start = Some(i);
            }
            i += 1;
            continue;
        }
        if is_end {
            if let Some(pos) = depth.iter().rposition(|n| *n == name) {
                depth.truncate(pos);
                if depth.is_empty() {
                    out.push((start, close));
                }
            }
            i = close;
            continue;
        }
        if depth.is_empty() {
            if let Some(t) = text_start.take() {
                out.push((t, i));
            }
            start = i;
        }
        if name == "script" || name == "style" || name == "textarea" {
            let pat = format!("</{name}");
            let e = html[close..].to_ascii_lowercase().find(&pat).map(|p| close + p).unwrap_or(b.len());
            let e = html[e..].find('>').map(|p| e + p + 1).unwrap_or(b.len());
            if depth.is_empty() {
                out.push((start, e));
            }
            i = e;
            continue;
        }
        if VOID.contains(&name.as_str()) || tag.ends_with('/') {
            if depth.is_empty() {
                out.push((start, close));
            }
        } else {
            depth.push(name);
        }
        i = close;
    }
    if let Some(t) = text_start {
        out.push((t, b.len()));
    }
    if !depth.is_empty() {
        out.push((start, b.len()));
    }
    out
}

/// 要素の開始タグ・中身・終了タグに分ける。
fn inner(el: &str) -> Option<(&str, &str, &str)> {
    let open_end = el.find('>')? + 1;
    let close_start = el.rfind("</")?;
    if close_start < open_end {
        return None;
    }
    Some((&el[..open_end], &el[open_end..close_start], &el[close_start..]))
}

struct Seen {
    videos: HashSet<String>,
    text: String,
}

/// タグの境目で区切った本文の断片(空白は詰める)。
fn segments(html: &str) -> Vec<String> {
    static RAW: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
        regex::Regex::new(r"(?is)<script\b.*?</script\s*>|<style\b.*?</style\s*>|<!--.*?-->|<[^>]*>").unwrap()
    });
    RAW.split(html)
        .map(|t| html_escape::decode_html_entities(t).split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|t| !t.is_empty())
        .collect()
}

/// 本文の断片(タグの境目ごと)のうち、まだ出ていない断片の文字数の合計。
/// 見出しだけ違う・飾りが違う、といった「ほぼ同じ文書」を重複とみなすため(新しい文が
/// 1つでも入っていれば重複にしない)。4文字未満の断片は判定に使わない。
fn uncovered_chars(block: &str, seen: &str) -> usize {
    segments(block)
        .iter()
        .filter(|seg| seg.chars().count() >= 4 && !seen.contains(seg.as_str()))
        .map(|seg| seg.chars().count())
        .sum()
}

/// 判定に使う断片(4文字以上)の文字数の合計。
fn plain_len_of(block: &str) -> usize {
    segments(block).iter().map(|s| s.chars().count()).filter(|n| *n >= 4).sum()
}

/// aruaru.tokyo 側の1かたまりから、既に出たもの(動画・文書)を取り除いて返す。
fn dedupe(block: &str, seen: &mut Seen) -> String {
    let t = block.trim_start();
    let lower: String = t.chars().take(10).collect::<String>().to_ascii_lowercase();
    if lower.starts_with("<script") || lower.starts_with("<style") || lower.starts_with("<!--") || t.is_empty() {
        return block.to_string();
    }
    let vids = video_ids(block);
    let text = plain_text(block);
    let tlen = text.chars().count();
    let new_vids = vids.iter().filter(|v| !seen.videos.contains(*v)).count();
    if vids.is_empty() && tlen == 0 {
        return block.to_string(); // 画像だけ・空の飾りなど
    }
    let uncovered = if seen.text.contains(&text) { 0 } else { uncovered_chars(block, &seen.text) };
    // 文書: 新しい文が無ければ重複。動画: すべて既出で、新しい文が題名程度(120文字未満)なら重複。
    let whole_dup = if vids.is_empty() { tlen >= 20 && uncovered < 20 } else { new_vids == 0 && uncovered < 120 };
    if whole_dup {
        return String::new();
    }
    // 中に複数のかたまりがあれば、ひとつずつ判定する(既出の動画や文書が混ざっている場合)。
    if let Some((open, body, close)) = inner(block) {
        let kids = children(body);
        let elems = kids.iter().filter(|(a, _)| body[*a..].starts_with('<')).count();
        let mixed = new_vids < vids.len() || uncovered < plain_len_of(block);
        if elems >= 2 && (vids.len() >= 2 || tlen > 1500 || mixed) {
            let mut out = String::from(open);
            for (a, e) in kids {
                out.push_str(&dedupe(&body[a..e], seen));
            }
            out.push_str(close);
            return out;
        }
    }
    seen.videos.extend(vids);
    seen.text.push(' ');
    seen.text.push_str(&text);
    block.to_string()
}

fn body_of(html: &str) -> &str {
    let lower = html.to_ascii_lowercase();
    let s = lower.find("<body").and_then(|p| html[p..].find('>').map(|q| p + q + 1)).unwrap_or(0);
    let e = lower.rfind("</body").unwrap_or(html.len());
    if e > s { &html[s..e] } else { html }
}

/// aruaru.tokyo の `<style>` を融合部分の中だけに効かせる(`@scope`)。
fn scope_styles(html: &str) -> String {
    static STYLE: once_cell::sync::Lazy<regex::Regex> =
        once_cell::sync::Lazy::new(|| regex::Regex::new(r"(?is)(<style\b[^>]*>)(.*?)(</style\s*>)").unwrap());
    STYLE
        .replace_all(html, |c: &regex::Captures| format!("{}@scope (.nevico-aruaru) {{\n{}\n}}{}", &c[1], &c[2], &c[3]))
        .into_owned()
}

/// トップの融合: audiocafe.tokyo(ロゴは nevico.jp)+ aruaru.tokyo の重ならない部分。
pub fn fuse_top(ac_html: &str, ar_html: &str) -> String {
    let mut seen = Seen { videos: video_ids(ac_html), text: plain_text(ac_html) };
    let ar_body = body_of(ar_html);
    let mut part = String::new();
    for (a, e) in children(ar_body) {
        part.push_str(&dedupe(&ar_body[a..e], &mut seen));
    }
    let part = scope_styles(&part);
    // 重複として除いたかたまりの要素を、残ったスクリプトが探すことがある。
    // 見つからなくても止まらないよう `getElementById(..).x` を `?.` にする。
    static GEBI: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
        regex::Regex::new(r"(document\.(?:getElementById|querySelector)\('[^'()]*'\))\.(addEventListener|classList)\b").unwrap()
    });
    // 代入先になりうるもの(`.style.x = ...` など)は `?.` にできない(構文エラーになる)ので対象外。
    let part = GEBI.replace_all(&part, "$1?.$2");
    let section = format!(
        "\n<section class=\"nevico-aruaru\" id=\"aruaru-tokyo\" style=\"border-top:3px solid #ff7a45;margin-top:2rem;padding-top:1rem\">\n\
<p style=\"text-align:center;font-weight:800;font-size:1.3rem;margin:.5rem 0 1rem\">aruaru.tokyo</p>\n{part}\n</section>\n"
    );
    let ac = swap_logo(ac_html);
    match ac.to_ascii_lowercase().rfind("</body") {
        Some(p) => format!("{}{}{}", &ac[..p], section, &ac[p..]),
        None => format!("{ac}{section}"),
    }
}

/// nevico.jp 用の受け口(127.0.0.1:4402)を起動する。GET/HEAD を扱う。
pub async fn spawn() -> std::io::Result<()> {
    let router = hyper_compat::Router::new()
        .fallback(std::sync::Arc::new(|req, _p| Box::pin(async move { proxy(req).await })));
    let (_, handle) = hyper_compat::serve(router, LISTEN.parse().unwrap()).await?;
    tracing::info!("nevico.jp listening on {LISTEN}");
    tokio::spawn(async move {
        let _ = handle.await;
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps_only_logo() {
        let html = r#"<span class="logo">audiocafe.tokyo</span><a href="https://audiocafe.tokyo/">audiocafe.tokyo</a>
<script>var TEXT = 'audiocafe.tokyo'; ctx.measureText('audiocafe');</script><script>const TEXT = 'audiocafe.tokyo';</script>"#;
        let out = swap_logo(html);
        assert!(out.contains(r#"<span class="logo">nevico.jp</span>"#));
        assert!(out.contains("var TEXT = 'nevico.jp';"));
        assert!(out.contains("const TEXT = 'nevico.jp';"));
        assert!(out.contains("measureText('nevico')"));
        assert!(out.contains(r#"<a href="https://audiocafe.tokyo/">audiocafe.tokyo</a>"#));
    }

    #[test]
    fn fuse_drops_duplicates() {
        let ac = r#"<html><body><span class="logo">audiocafe.tokyo</span>
<div><iframe src="https://www.youtube.com/embed/AAAAAAAAAAA"></iframe><p>同じ記事の本文がここにあります。とても長い説明文です。</p></div></body></html>"#;
        let ar = r#"<html><body>
<div class="space-video"><a href="https://youtu.be/AAAAAAAAAAA">dup</a></div>
<div class="space-video"><a href="https://youtu.be/BBBBBBBBBBB">新しい動画</a></div>
<div class="space-video"><a href="https://youtu.be/BBBBBBBBBBB">同じ動画の2回目</a></div>
<section><h2>記事</h2><p>同じ記事の本文がここにあります。とても長い説明文です。</p></section>
<section><h2>新しい記事</h2><p>aruaru.tokyo だけにある文章です。</p></section>
<style>.x{color:red}</style>
</body></html>"#;
        let out = fuse_top(ac, ar);
        assert!(out.contains(r#"<span class="logo">nevico.jp</span>"#));
        assert_eq!(out.matches("AAAAAAAAAAA").count(), 1, "既出の動画は除く");
        assert_eq!(out.matches("BBBBBBBBBBB").count(), 1, "aruaru内の重複も除く");
        assert!(out.contains("新しい記事"));
        assert!(!out.contains("<h2>記事</h2>"), "既出の文書は除く");
        assert!(out.contains("@scope (.nevico-aruaru)"));
        assert!(out.find("nevico-aruaru").unwrap() < out.rfind("</body>").unwrap());
    }

    #[test]
    fn children_splits_top_level() {
        let h = r#"<div><p>a</p></div>text<img src=x><script>if(a<b){}</script><section>s</section>"#;
        let k: Vec<&str> = children(h).into_iter().map(|(a, e)| &h[a..e]).collect();
        assert_eq!(k, vec!["<div><p>a</p></div>", "text", "<img src=x>", "<script>if(a<b){}</script>", "<section>s</section>"]);
    }

    #[test]
    fn routes_index_php_to_legacy() {
        assert_eq!(backend_url("/"), "http://127.0.0.1:4400/");
        assert_eq!(backend_url("/aruaru?x=1"), "http://127.0.0.1:4400/aruaru?x=1");
        assert_eq!(backend_url("/index.php"), "http://127.0.0.1:4401/");
        assert_eq!(backend_url("/index.php?a=b"), "http://127.0.0.1:4401/?a=b");
    }
}

#[cfg(test)]
mod real_data {
    /// 実データでの確認用(`NEVICO_AC`・`NEVICO_AR`・`NEVICO_OUT` を指定して `--ignored` で実行)。
    #[test]
    #[ignore]
    fn fuse_real_files() {
        let ac = std::fs::read_to_string(std::env::var("NEVICO_AC").unwrap()).unwrap();
        let ar = std::fs::read_to_string(std::env::var("NEVICO_AR").unwrap()).unwrap();
        let t = std::time::Instant::now();
        let out = super::fuse_top(&ac, &ar);
        eprintln!("fuse {} ms, ac {} ar {} out {}", t.elapsed().as_millis(), ac.len(), ar.len(), out.len());
        std::fs::write(std::env::var("NEVICO_OUT").unwrap(), out).unwrap();
    }
}
