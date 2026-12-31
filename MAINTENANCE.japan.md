# メンテナンス説明書

このファイルは `tools/update_maintenance.py` が自動で作ります。手で直すのは「メモ」の欄だけにしてください。英語版: [MAINTENANCE.md](MAINTENANCE.md)

## 分担

- **HTML・CSS・JavaScript**: 画面の文章、写真、YouTube
- **Rust + Poem**: 自動収集、ログイン、データベース、AI

## 文章の直し方

1. 直したい文章の一部で、リポジトリ内を検索します。
2. 下の表で、HTML ファイルか Rust の中かを確かめます。
3. タグ(`<p>` や `<a href=...>`)は残して、間の文章を直します。
4. Rust の中の文章は `r#"` から `"#` までの間だけを直します。
5. **HTML も Rust に組み込まれるため、反映にはビルドと配備が必要です。VPS ではビルドしません。**

## YouTube(サムネイルをクリックして再生する見本。`VIDEO_ID` を入れ替える)

```html
<a href="https://www.youtube.com/watch?v=VIDEO_ID"
   onclick="this.outerHTML='<iframe src=&quot;https://www.youtube-nocookie.com/embed/VIDEO_ID?autoplay=1&quot; allow=&quot;autoplay; fullscreen&quot; style=&quot;width:100%;aspect-ratio:16/9;border:0&quot;></iframe>';return false">
  <img src="https://i.ytimg.com/vi/VIDEO_ID/hqdefault.jpg" width="480" height="360" loading="lazy" alt="play video" style="max-width:100%;height:auto">
</a>
```

写真は `width` と `height` を書くと、スクロール中のずれやちらつきが減ります。

## 文章の場所 (15)

| 名前 | 場所 | 種類 |
|---|---|---|
| `SITE_SEARCH_HTML` | `src/site_search.html` | HTML ファイル |
| `JOB_SEEKING_HTML` | `src/main.rs` 45 行目 | Rust の中 |
| `GITHUB_LINE_HTML` | `src/main.rs` 68 行目 | Rust の中 |
| `SMARTPHONE_LINK_HTML` | `src/main.rs` 86 行目 | Rust の中 |
| `EASYWEB_LINE_HTML` | `src/main.rs` 87 行目 | Rust の中 |
| `TOP_AMP_HTML` | `src/main.rs` 89 行目 | Rust の中 |
| `AUDIO_RECOMMENDATIONS_HTML` | `src/recommended_audio.html` | HTML ファイル |
| `TOP_VIDEO_HTML` | `src/main.rs` 110 行目 | Rust の中 |
| `AI_DRIVEN_RESEARCH_HTML` | `src/main.rs` 1142 行目 | Rust の中 |
| `ONLINE_LEARNING_LIST_HTML` | `src/main.rs` 1149 行目 | Rust の中 |
| `AEON_TRAINING_HTML` | `src/main.rs` 2879 行目 | Rust の中 |
| `AMP_LINK_HTML` | `src/main.rs` 2924 行目 | Rust の中 |
| `HITACHI_VIDEOS_HTML` | `src/hitachi_videos.html` | HTML ファイル |
| `LAWN_LINK_HTML` | `src/main.rs` 2926 行目 | Rust の中 |
| `HDD_LINKS_HTML` | `src/main.rs` 2927 行目 | Rust の中 |

## ページの部品

| ファイル | 行 | YouTube |
|---|---|---|
| `assets/smartphone-corner.html` | 161 | 0 |
| `deploy/diet/diet.js` | 50 | 0 |
| `src/hitachi_videos.html` | 198 | 40 |
| `src/recommended_audio.html` | 24 | 0 |
| `src/site_search.html` | 41 | 0 |
| `src/yf23_videos.html` | 73 | 18 |

多言語ページ: 51 (`templates/i18n/<page>/<lang>.html`)

## Rust のファイル

| ファイル | 行 | 役割(名前から推定) |
|---|---|---|
| `src/cron.rs` | 863 | 自動収集・定期処理 |
| `src/i18n_pages.rs` | 68 | 多言語 |
| `src/i18n_pages_list.rs` | 55 | 多言語 |
| `src/lady_cron.rs` | 259 | 自動収集・定期処理 |
| `src/main.rs` | 3981 | サーバー本体と、まだ中にある文章 |
| `src/nevico.rs` | 497 | 自動収集・定期処理 |
| `src/scraper.rs` | 375 | 自動収集・定期処理 |
| `src/seed_urls.rs` | 365 | 自動収集・定期処理 |
| `src/static_files.rs` | 161 | ファイル配信 |
| `src/tech_cron.rs` | 1651 | 自動収集・定期処理 |

## メモ

<!-- notes:begin -->
(ここに書いた内容は自動更新でも残ります)
<!-- notes:end -->
