# PORTING.md — audiocafe-tokyo-rust お引越しファイル

> このファイル1枚で、他プロジェクトへ `audiocafe-tokyo-rust` を導入・移設できます。
> 対象バージョン: 0.3.0(2026-07-19、国旗クリック導線・翻訳リンク・
> YouTubeシリーズ切替を追加——詳細は`CLAUDE.md`のHANDOFFログ参照)。

## 0. このリポジトリのスコープ

`audiocafe-tokyo-rust`(旧フォルダ名 `audiocafe-tokyo-server`)は、
既存PHPモノリス [`audiocafe-tokyo`](https://github.com/aon-co-jp/audiocafe-tokyo)
(`index.php`単体445KB・189関数・8146行)をRust + **RPoem**
(`open-runo-router::hyper_compat`、外部`poem`クレートへの直接依存を
断つエコシステム方針、2026-07-19に移行完了)へ段階的に移行する
リポジトリ。既存PHP実装は上書きせず、独立した移行先として運用している。

**2026-07-19時点の到達度**:
トップページ(`/`)・`/aruaru`・`/aruaru-lady`・`/rakuten-mobile`の
**4ページ**は、PHP版と**内容+見た目(CSS/クラス構造)の両方が一致**
するレベルまで移植済みで、**本番`audiocafe.tokyo`ドメインで実際に
Rust版が稼働中**(nginx `location = /`および`location /aruaru/`等の
個別パスでプロキシ)。トップページは147/147言語カード全件・各カードの
全文エッセイ(政治・宗教等の主張を含め実際に公開済みの内容をそのまま
複製)・`cardLinks`・YouTube背景プレイヤー(**77件のシリーズ切替+
NEXT+OPEN/CLOSEパネル、再実装済み**)・無料壁紙コーナーまで含む。
さらに国旗画像自体がクリック可能(Google翻訳プロキシ経由でaudiocafe.tokyo
本体へ)、`.card-actions`の`/aruaru`・`/aruaru-lady`・`/rakuten-mobile`
リンクも選択言語のGoogle翻訳プロキシ経由になった(2026-07-19)。
このRustサイトは従来「クライアント側JSを持たない」方針だったが、
YouTubeシリーズ切替機能に限り小さな自己完結スクリプトを初めて導入した
(詳細・スコープ外事項は`CLAUDE.md`のHANDOFFログ2026-07-19エントリ参照)。

## 1. 持っていくもの(ファイル一覧)

```
audiocafe-tokyo-rust/
├── Cargo.toml / Cargo.lock
├── src/
│   ├── main.rs        # ルーティング・汎用レンダラー(render_value_generic)・複合ページ
│   ├── scraper.rs      # /discover 用スクレイピングロジック(旧PHPの実アルゴリズム部分)
│   └── seed_urls.rs    # シードURL360件(機械的にそのまま移植)
├── PORTING.md(本ファイル)
├── CLAUDE.md
└── README.md
```

丸ごと移設する場合はフォルダごとコピーして `cargo build --release` が
通れば移設成功。

## 2. ビルド・起動

```bash
cargo build --release
./target/release/audiocafe-tokyo-server   # 既定バインド 127.0.0.1:4400
```

## 3. ページ構成

- `/` — 対応済みランキング一覧
- `/ranking/:slug` — 個別ランキング表示(`aruaru-caba`/`aruaru-eikaiwa`/`aruaru-jukujo-caba`等、全8種)
- `/page/:slug` — 複合ページ(`aruaru`/`aruaru-lady`/`rakuten-mobile`、複数キャッシュを1ページに統合)
- `/discover` — 動画・記事・写真収集ページ(`src/scraper.rs`、シードURL360件から収集)
- `/healthz` — ヘルスチェック

## 4. データ取得方式

`*-cache.json`(PHP側がファイルベースで生成し `https://audiocafe.tokyo/`
直下に静的公開しているジャンル別ランキングキャッシュ)を**HTTP経由で
取得**し(サーバー間の直接ファイル共有を前提にしない疎結合設計)、
[`rust_json::parse_strict`](https://github.com/aon-co-jp/Rust-JSON)で
パースして `render_value_generic`(`src/main.rs`)で汎用的にレンダリングする。
キャッシュのスキーマは8種類あるが、形状ごとの専用コードは書かず、
完全再帰の汎用レンダラー1つで全種類をカバーしている。

移設先で別のキャッシュJSON形状が増えても、既存の`render_value_generic`
がそのまま通用するかをまず確認し、専用コードの追加は最終手段とすること。

## 5. まだ移植していないもの(ごまかさず明記、2026-07-19更新)

- **PHP版の元の遷移先選択モーダル(`#acNavChoiceModal`)自体のJS
  アニメーション**: 到達できる行き先(audiocafe.tokyo本体/aruaru/
  aruaru-lady/rakuten-mobile/aruaru.tokyo/Google Translate、いずれも
  国旗画像・`.card-actions`双方から選択言語のGoogle翻訳プロキシ経由で
  到達可能)は同一だが、モーダルの開閉演出自体は静的直リンクのまま。
- **YouTube再生リストのシリーズ機能(`SEARCH_SERIES`、実際は77件——
  旧HANDOFFの「84件」という記載は未検証の見積もりで、Node.jsでの
  lossless評価により77件と訂正)**: 2026-07-19に復活済み。77件全ての
  シリーズボタン・NEXTでのキュー送り・OPEN/CLOSEパネル切替を実装
  (このRustサイト初のクライアント側JS、小さな自己完結スクリプト)。
  ただし、PHP版が持つYouTube IFrame API連携(自動キュー送り・
  シャッフル・検索駆動の動画切替アニメーション)は対象外——
  NEXTボタンでの手動送りのみ。非再生可能なシリーズ(`results?
  search_query=`のみ等)は実際のYouTube検索結果ページへ新規タブで
  遷移(`audiocafe.tokyo/CLAUDE.md`のスクレイプ禁止方針を踏襲)。
- 多言語版(`index-en.php`・`index-fr.php`等、`/aruaru/`だけで12言語)— 日本語版相当のみ。トップページの言語カード経由でのGoogle翻訳プロキシ閲覧は可能。
- **`/cancer`・`/Python`・`/video`・`/world`(削除予定)ディレクトリ**:
  静的コンテンツ・配布ツールファイルで、Rust側では未移植のままnginxの
  静的配信(PHP版と同じドキュメントルート)に依存している。
- クライアント側JavaScriptの演出のうち、上記のYouTubeシリーズ切替
  以外の細部(検索駆動の動画切替アニメーション、シャッフル等)。

## 6. 本番デプロイ(2026-07-19、カットオーバー実施済み)

VPS上 `/root/audiocafe-tokyo-rust`(GitHubからclone、git管理下)で
`cargo build --release`、systemdサービス化
(`audiocafe-tokyo-rust.service`、`127.0.0.1:4400`)。

`/etc/nginx/conf.d/audiocafe.tokyo.conf`に以下を追加し、**本番
`https://audiocafe.tokyo/`で実際にRust版が稼働中**:
- `location = /`(完全一致のみ、prefix matchより優先)→ `127.0.0.1:4400/`
- `location /aruaru/`・`/aruaru-lady/`・`/rakuten-mobile/`
  (各prefix match)→ `127.0.0.1:4400/aruaru`等

これら以外の全パス(`location /`のprefix match、`/top/`・`/cancer/`・
`/Python/`・`/video/`・静的キャッシュJSON等)は**無変更のままPHP側が
処理を継続**——`location =`は完全一致のみを奪うnginxの通常規則を
利用しているため、既存コンテンツへの影響は無い。設定変更前は必ず
`cp audiocafe.tokyo.conf audiocafe.tokyo.conf.bak-<timestamp>`で
バックアップを取ってから編集すること。

他環境へ移設する場合は、まず対象ドメインの実際のドキュメントルート
構成(このドメイン固有の`/top/`等の個人情報・配布物ディレクトリの
有無)を調査してから、同じ「完全一致のみを奪う」パターンで安全に
段階的カットオーバーすること——`location /`を丸ごと置き換えると、
Rust側に実装のないパスが軒並み404になる実害があることを確認済み
(`CLAUDE.md`のHANDOFFログ2026-07-19参照)。

## 7. 命名規約

- クレート名・バイナリ名: `audiocafe-tokyo-server`(実行ファイル名は移行時のまま据え置き)
- リポジトリ名・フォルダ名: `audiocafe-tokyo-rust`(2026-07-18、ローカルフォルダ名をリモートリポジトリ名に合わせて改名)

## 8-1. `assets/search_series.json`(YouTube再生リストシリーズ)のデータ整備注意点(2026-07-29追記)

- `search_series.json`は`include_str!`でコンパイル時に埋め込まれる
  ため、**このJSON/対応するPHP版`index.php`内の同名データを編集して
  もpushしただけでは本番に反映されない**——必ずVPS側で`git pull`→
  `cargo build --release`→`systemctl restart audiocafe-tokyo-rust`
  (PHP側は`index.php`を`/var/www/audiocafe.tokyo/`へ直接アップロード)
  まで行い、実HTTPで反映を確認すること(2026-07-29に実際にこの手順を
  怠り、ユーザーから「pushしたのに反映されていない」と指摘された
  実障害あり、詳細はCLAUDE.md HANDOFF参照)。
- 動画IDを1本も含まないシリーズ(会社公式サイト・Google検索/画像検索
  リンクのみ等)は、`s.urls`の**最初のURLをそのまま**リンク先として
  使う設計(2026-07-29修正、旧実装はラベル文字列から常にYouTube検索を
  勝手に合成する実バグがあった)。新しいシリーズを追加する際、動画を
  含めないなら`urls`に実際に開いてほしいURLを1件だけ入れること。

## 8. 移植・拡張時の注意

新しいキャッシュJSONの形状が増えた場合は、まず既存の汎用レンダラー
(`render_value_generic`)で描画できるかを試すこと。形状別の専用コードを
安易に追加すると、8種類対応時に一度解消した「形状ごとの分岐地獄」に
逆戻りする。技術選定・PHP側アルゴリズムの解釈で迷う場合は、
学習データからの推測のみに頼らず、実際のVPS上のPHPソース・実データを
確認してから移植すること。

## オンライン学習サイト・AI駆動開発の研究記事の掲載と引越し(2026-10-08/14)
`/aruaru`の一番上と「おすすめ学習サービスTOP50」の冒頭に、オンライン学習サイト5件と研究記事(`ONLINE_LEARNING_LIST_HTML` / `AI_DRIVEN_RESEARCH_HTML`)を追加。本番で表示確認済み(`aruaru.tokyo/aruaru/`のミラーにも出る)。
**未了**: AIが作った学習リンク(`aruaru/aruaru-tech-learning-ai-cache.json`、80技術・約770件、価格欄は訂正済み)のRust版への表示。
**お引越し**: 本番は`/root/audiocafe-tokyo-rust`で`cargo build --release`→`systemctl restart audiocafe-tokyo-rust.service`(ポート4400)。キャッシュJSONは`/var/www/audiocafe.tokyo`から読むため、PHP側の毎朝クロールが先に必要。
手順全体・systemd・nginxの設定は`audiocafe-tokyo`の`PORTING.md`と`deploy/vps/`。

## API 方針: REST 全廃・gRPC / Connect へ (2026-11-04)

### 日本語
- **REST は全廃する。新しい API は REST で作らない。** ブラウザや `curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`、本文は JSON)、サービス間は **gRPC / gRPC-web**(RPoem の管理API `open_runo.admin.v1.Admin` と同じ流儀)。ストリーミングは、必要になってから。
- **既存の REST は、触るときに順に移す。** 移したら旧 REST の経路は消す。移行が終わるまで残るが、**新規には追加しない**。
- **JSON は RS-JSON に統一**する(読み込みは `from_str_secure` / `parse_secure` でサイズ・深さ・重複キーの上限つき、書き出しは `rust_json::fast`)。ブラウザの WASM に `prost` は入れない(サイズが増えるため)。
- **例外(自分たちの API ではなく、相手の規格が決めているもの)**: ACME、OAuth/OIDC のコールバック、第三者(GitHub など)からの Webhook、ヘルスチェック、静的ファイル配信、OTLP など。これらは規格どおりの HTTP を受ける。
- 参考実装: `RPoem`(`open_runo.admin.v1.Admin`)、`open-easy-web`(`server/src/connect.rs`、`proto/open_easy_web/admin/v1/admin.proto`)。
- ※ このリポジトリのコードが既に方針どおりかどうかは、各リポジトリの現状による。この節は方針の記録であり、コードの変更を意味しない。

### English
- **REST is being abolished. New APIs are not built as REST.** APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`, JSON body); service-to-service calls use **gRPC / gRPC-web** (the same style as RPoem's admin API `open_runo.admin.v1.Admin`). Streaming only when it is actually needed.
- **Existing REST endpoints are migrated one by one, when they are touched.** The old REST route is removed once migrated. Until migration is finished they remain, but **no new ones are added**.
- **JSON is unified on RS-JSON**: reading with `from_str_secure` / `parse_secure` (size, depth and duplicate-key limits), writing with `rust_json::fast`. `prost` is not put into browser WASM (it would grow the binary).
- **Exceptions (shapes dictated by someone else's standard, not our own API)**: ACME, OAuth/OIDC callbacks, webhooks from third parties (e.g. GitHub), health checks, static file serving, OTLP, and so on. These accept plain HTTP as the standard requires.
- Reference implementations: `RPoem` (`open_runo.admin.v1.Admin`) and `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Note: whether the code in a given repository already follows this policy depends on that repository. This section records the policy; it does not mean the code has been changed.

### Deutsch (KI-Übersetzung, redaktionell überarbeitet; noch nicht von Muttersprachlern geprüft)
- **REST wird vollständig abgeschafft; neue APIs entstehen nicht mehr als REST.** APIs, die aus dem Browser oder per `curl` aufgerufen werden, verwenden **unäre Connect-Aufrufe** (`POST /<Paket>.<Service>/<Methode>`, `content-type: application/json`, JSON-Body). Zwischen Diensten kommen **gRPC bzw. gRPC-web** zum Einsatz, im selben Stil wie die Admin-API von RPoem (`open_runo.admin.v1.Admin`). Streaming wird erst ergänzt, wenn es tatsächlich gebraucht wird.
- **Bestehende REST-Endpunkte werden schrittweise umgestellt, und zwar immer dann, wenn man ohnehin an ihnen arbeitet.** Sobald ein Endpunkt umgestellt ist, wird die alte REST-Route entfernt. Bis zum Abschluss der Migration bleiben die übrigen bestehen, es werden aber **keine neuen mehr hinzugefügt**.
- **JSON wird einheitlich über RS-JSON verarbeitet**: Gelesen wird mit `from_str_secure` bzw. `parse_secure` (mit Obergrenzen für Größe, Verschachtelungstiefe und doppelte Schlüssel), geschrieben mit `rust_json::fast`. `prost` wird nicht in das Browser-WASM aufgenommen, da es die Datei vergrößern würde.
- **Ausnahmen (Schnittstellen, deren Form ein fremder Standard vorgibt und die nicht zu unserer eigenen API gehören)**: ACME, OAuth/OIDC-Callbacks, Webhooks von Drittanbietern (z. B. GitHub), Health-Checks, die Auslieferung statischer Dateien, OTLP und Ähnliches. Diese nehmen, wie vom jeweiligen Standard verlangt, gewöhnliches HTTP entgegen.
- Referenzimplementierungen: `RPoem` (`open_runo.admin.v1.Admin`) und `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Hinweis: Ob der Code eines einzelnen Repositorys diese Richtlinie bereits erfüllt, hängt vom jeweiligen Repository ab. Dieser Abschnitt dokumentiert lediglich die Richtlinie; er besagt nicht, dass der Code schon angepasst wurde.

### Русский (перевод выполнен с помощью ИИ и отредактирован; носителями языка пока не проверен)
- **От REST мы полностью отказываемся; новые API больше не создаются в стиле REST.** API, к которым обращаются из браузера или через `curl`, используют **унарные вызовы Connect** (`POST /<пакет>.<Service>/<Method>`, `content-type: application/json`, тело запроса — JSON). Для взаимодействия между сервисами применяются **gRPC и gRPC-web** — в том же стиле, что и административный API RPoem (`open_runo.admin.v1.Admin`). Потоковая передача данных добавляется лишь тогда, когда в ней действительно возникает необходимость.
- **Существующие REST-эндпоинты переводятся поэтапно — по мере того, как с ними приходится работать.** После перевода старый REST-маршрут удаляется. Пока миграция не завершена, оставшиеся эндпоинты сохраняются, но **новые не добавляются**.
- **Работа с JSON унифицирована на основе RS-JSON**: чтение — через `from_str_secure` или `parse_secure` (с ограничениями на размер, глубину вложенности и повторяющиеся ключи), запись — через `rust_json::fast`. `prost` в браузерный WASM не включается, поскольку это увеличило бы размер файла.
- **Исключения (интерфейсы, форму которых определяет чужой стандарт, а не наш собственный API)**: ACME, обратные вызовы OAuth/OIDC, вебхуки сторонних сервисов (например, GitHub), проверки работоспособности, раздача статических файлов, OTLP и тому подобное. Такие интерфейсы принимают обычный HTTP, как того требует соответствующий стандарт.
- Эталонные реализации: `RPoem` (`open_runo.admin.v1.Admin`) и `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Примечание: соответствует ли код конкретного репозитория этой политике, зависит от самого репозитория. Данный раздел лишь фиксирует политику и не означает, что код уже изменён.

## API 方針の補足: 用語の整理と使い分け (2026-11-04)

### 日本語
**1つに統一するものではなく、別の層の話です。** 「REST の代わり」になるのは Connect・gRPC・GraphQL だけで、WASM は画面を作る技術です。

| 用語 | 何か | REST の代わりか |
|---|---|---|
| REST | URL と HTTP メソッドで操作を表す API の作り方 | 全廃する側 |
| **Connect** | `POST /サービス名/メソッド名` に JSON を送る形式。`curl` でもブラウザの `fetch` でも呼べる | はい(**採用**) |
| **gRPC** | 同じ「サービス/メソッド」の考え方を、バイナリ(protobuf)と HTTP/2 で行う形式。速く、ストリーミングも得意 | はい(**サービス同士に採用**) |
| gRPC-web | gRPC のブラウザ向けの変形版 | はい(必要なら) |
| GraphQL | 欲しい項目を問い合わせる形式 | 一部だけ(**問い合わせ(読み取り)専用**) |
| WASM | Rust をブラウザの中で動かす仕組み | いいえ(画面を作る技術) |

- **ブラウザの画面や `curl` から呼ぶ API は Connect**(POST、JSON を RS-JSON で読み書き)。ブラウザの WASM は素の gRPC を話せず、Connect なら `fetch` のままで、`prost` を足さずに済む(画面のサイズも増えない)。
- **サービス同士の通信(サーバー間、重い処理、ストリーミング)は gRPC。** 多くは Connect で足りるので、ストリーミングが必要になった所だけ gRPC に上げる。
- **GraphQL は、まとめて問い合わせたいときの読み取り専用。** 書き込み(操作)には使わない。
- **WASM は画面を作る技術として、そのまま使う。** 画面から呼ぶ API が Connect になっただけ。
- 外部の規格が形を決めるもの(ACME、OAuth のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)は、規格どおりの HTTP のまま。
- **迷ったら Connect。**

### English
**These are not alternatives to unify; they sit at different layers.** Only Connect, gRPC and GraphQL can replace REST; WASM is a way to build the UI.

| Term | What it is | Replaces REST? |
|---|---|---|
| REST | API style that expresses operations through URLs and HTTP methods | The thing being abolished |
| **Connect** | `POST /Service/Method` with a JSON body; callable from `curl` and from a browser `fetch` | Yes (**adopted**) |
| **gRPC** | The same service/method idea over binary (protobuf) and HTTP/2; fast, good at streaming | Yes (**for service-to-service**) |
| gRPC-web | A browser-friendly variant of gRPC | Yes (if needed) |
| GraphQL | A query language: ask for exactly the fields you want | Partly (**read-only queries**) |
| WASM | Runs Rust inside the browser | No (a UI technology) |

- **APIs called from browser screens or `curl` use Connect** (POST, JSON read and written with RS-JSON). Browser WASM cannot speak plain gRPC; with Connect it stays a `fetch`, and `prost` is not needed (the binary does not grow).
- **Service-to-service calls (server to server, heavy work, streaming) use gRPC.** Connect is enough in most places; move a call to gRPC only where streaming is actually needed.
- **GraphQL is read-only**, for queries that gather several pieces of data. It is not used for writes (operations).
- **WASM stays as the way to build the UI.** The API it calls simply became Connect.
- Interfaces whose shape an outside standard dictates (ACME, OAuth callbacks, third-party webhooks, health checks, static files, OTLP) stay plain HTTP.
- **When in doubt, use Connect.**

### Deutsch (KI-Übersetzung, sprachlich überarbeitet; noch nicht von Muttersprachlern geprüft)
**Es geht nicht darum, eine einzige Technik auszuwählen – die Begriffe liegen auf unterschiedlichen Ebenen.** Als Ersatz für REST kommen nur Connect, gRPC und GraphQL in Frage; WASM dagegen ist eine Technik, mit der die Benutzeroberfläche gebaut wird.

| Begriff | Was ist das? | Ersatz für REST? |
|---|---|---|
| REST | Ein API-Stil, bei dem Operationen über URLs und HTTP-Methoden ausgedrückt werden | wird abgeschafft |
| **Connect** | `POST /Dienst/Methode` mit JSON im Body; aufrufbar mit `curl` ebenso wie mit `fetch` im Browser | ja (**gewählt**) |
| **gRPC** | Dasselbe Prinzip aus Dienst und Methode, aber über binäres protobuf und HTTP/2; schnell und gut für Streaming geeignet | ja (**zwischen Diensten**) |
| gRPC-web | Eine für den Browser angepasste Variante von gRPC | ja (bei Bedarf) |
| GraphQL | Abfragesprache, mit der man genau die benötigten Felder anfordert | teilweise (**nur für lesende Abfragen**) |
| WASM | Führt Rust-Code direkt im Browser aus | nein (Technik für die Oberfläche) |

- **APIs, die von Browseroberflächen oder per `curl` aufgerufen werden, verwenden Connect** (POST; JSON wird mit RS-JSON gelesen und geschrieben). WASM im Browser kann kein reines gRPC sprechen. Mit Connect bleibt es bei einem gewöhnlichen `fetch`, und `prost` ist nicht nötig – die WASM-Datei wird dadurch nicht größer.
- **Für die Kommunikation zwischen Diensten (Server zu Server, rechenintensive Aufgaben, Streaming) wird gRPC eingesetzt.** In den meisten Fällen reicht Connect aus; auf gRPC wird nur dort umgestellt, wo Streaming tatsächlich gebraucht wird.
- **GraphQL dient ausschließlich lesenden Abfragen**, wenn mehrere Informationen gebündelt abgefragt werden sollen. Für Schreibzugriffe (Operationen) wird es nicht verwendet.
- **WASM bleibt die Technik für die Oberfläche.** Geändert hat sich lediglich, dass die aufgerufene API nun auf Connect beruht.
- Schnittstellen, deren Form durch einen externen Standard festgelegt ist (ACME, OAuth-Callbacks, Webhooks von Drittanbietern, Health-Checks, statische Dateien, OTLP), bleiben gewöhnliches HTTP.
- **Im Zweifel: Connect.**

### Русский (перевод выполнен с помощью ИИ и литературно отредактирован; носителями языка пока не проверен)
**Это не варианты, из которых нужно выбрать один, а технологии разных уровней.** Заменить REST могут только Connect, gRPC и GraphQL; WASM же — это способ создания пользовательского интерфейса.

| Термин | Что это | Заменяет REST? |
|---|---|---|
| REST | Стиль построения API, при котором операции выражаются через URL и HTTP-методы | отменяется |
| **Connect** | `POST /Сервис/Метод` с телом в формате JSON; вызывается как из `curl`, так и из браузерного `fetch` | да (**выбран**) |
| **gRPC** | Тот же принцип «сервис — метод», но поверх двоичного формата protobuf и HTTP/2; работает быстро и хорошо подходит для потоковой передачи | да (**для связи между сервисами**) |
| gRPC-web | Адаптированный для браузера вариант gRPC | да (при необходимости) |
| GraphQL | Язык запросов: клиент запрашивает ровно те поля, которые ему нужны | частично (**только запросы на чтение**) |
| WASM | Позволяет выполнять код на Rust прямо в браузере | нет (технология для интерфейса) |

- **API, которые вызываются из браузерных интерфейсов или через `curl`, строятся на Connect** (POST; JSON читается и записывается через RS-JSON). Браузерный WASM не умеет работать с «чистым» gRPC. С Connect достаточно обычного `fetch`, а `prost` не требуется — размер WASM-файла не увеличивается.
- **Для обмена между сервисами (сервер — сервер, ресурсоёмкие задачи, потоковая передача) применяется gRPC.** В большинстве случаев достаточно Connect; на gRPC переходят только там, где потоковая передача действительно необходима.
- **GraphQL используется только для чтения**, когда нужно получить сразу несколько связанных данных. Для записи (операций) он не применяется.
- **WASM по-прежнему остаётся технологией для интерфейса.** Изменилось лишь то, что вызываемый им API теперь построен на Connect.
- Интерфейсы, форма которых задана внешним стандартом (ACME, обратные вызовы OAuth, вебхуки сторонних сервисов, проверки работоспособности, статические файлы, OTLP), остаются обычным HTTP.
- **Если есть сомнения — выбирайте Connect.**

## aruaru-llm 呼び出しの Connect 化 (2026-11-05)

- aruaru-llm の REST 全廃に伴い、本リポジトリの呼び出し先を `POST /aruaru_llm.v1.Llm/<Method>`(JSON本文)へ変更した(旧 `/v1/...` は aruaru-llm 側で削除済み)。
- 対象は aruaru-llm を呼ぶ箇所のみ。本リポジトリ自身のAPI・他サービス(aruaru-search 等)の呼び出しは別途。
- 未検証: ビルド/実サーバー往復(aruaru-llm の `connect-migration` ブランチが VPS 未反映のため)。aruaru-llm の main マージ・VPS反映と同時に反映すること。

## 2026-11-09 キャッシュJSONの読み込みを parse_secure_sonic へ(完了)
- `src/main.rs` のキャッシュJSONを `rust_json::parse_secure_sonic`(上限: 16MiB・深さ32・重複キー拒否)+ `sonic_rs::Value` で読む形に切替(`a949306`)。
- 旧 `serde_json::Value` はキーがアルファベット順だったため `sorted_entries` で同じ順に揃えた。擬似データ(入れ子・未整列キー・数値・真偽値・null・URL・日本語・エスケープ)で旧/新の出力が**完全に同一**なことを実測し、cargo test 15件成功。
- 本番(`/root/audiocafe-tokyo-rust`)へWSLビルド→scp→入れ替え。反映前後で7ページ(/, /aruaru, /aruaru-lady, /rakuten-mobile, /discover, /summary, /healthz)のHTMLがバイト単位で同一。ロールバック用に旧バイナリは `target/release/audiocafe-tokyo-server.before-sonic-20261109`。
- 未適用: `cron.rs`・`scraper.rs` は `parse_strict` + `serde_json` のまま(小さな書き込み中心で速度の利点が薄い)。VPSの worktree `/root/repository/atr-sonic`(旧WIPブランチ)は不要になったが残してある。

## 2026-11-15 到達点・再開用メッセージ(別アカウントでの再開用)

### 日本語
- **到達点**: キャッシュJSONの読み込みを `rust_json::parse_secure_sonic`(上限16MiB・深さ32・重複キー拒否)+`sonic_rs::Value` へ切替済み(`a949306`)。旧実装と出力が完全に同一なことを疑似データで実測、`cargo test` 15件成功、本番(`/root/audiocafe-tokyo-rust`、WSLビルド→scp)へ反映し7ページ(`/` `/aruaru` `/aruaru-lady` `/rakuten-mobile` `/discover` `/summary` `/healthz`)がバイト単位で同一。旧バイナリは `target/release/audiocafe-tokyo-server.before-sonic-20261109`(ロールバック用)。
- **REST全廃**: 自前APIは0本(全ルートが表示ページ。例外のみ)。
- **未了**: `cron.rs`・`scraper.rs` は `parse_strict`+`serde_json` のまま(小さな書き込み中心)。表示速度の実測は未実施。VPSの旧worktree `/root/repository/atr-sonic`(ブランチ `sonic-switch-20261016`)は不要だが残してある。
- **落とし穴**: `/mnt/...` はGit Bashが書き換えるのでWSLはPowerShellから呼ぶ。VPSでビルドしない(WSLビルドのglibcは2.38までしか使わず、本番の2.39で動作確認済み)。出力の同一性確認は、`main`の旧版を別worktreeに作り、同じ一時テストを両方へ足して出力を比べる方法で行った。
- **別件(aruaru-IME v0.2.24〜0.2.25)**: Windowsインストーラーを管理者権限で無人試験し、インストール・エンジン起動(127.0.0.1:4660)・新経路 `POST /aruaru_ime.v1.Ime/Convert` 200・アンインストール(残り0・CLSID削除)を確認(v0.2.24時点、旧経路は当時は互換で200)。TSF DLLは新経路だけを呼ぶことをコードで確認。**未了**: 実アプリ(メモ帳等)での入力通し確認、候補窓・右クリックの目視、`components`(Qwen等)の導入、Android実機へのv0.2.24導入(Play Protect画面で停止、`rest-android`が担当)。試験用ファイルは `F:\_gen\ime-test`(`run.ps1`・`result.txt`)。

### 再開用メッセージ(そのまま貼り付け)
```
再開するリポジトリ: F:\_atr(audiocafe-tokyo-rust、GitHub: aon-co-jp/audiocafe-tokyo-rust)と F:\aruaru-IME(別件。手元は ahead 1 / behind 3 で未コミットのCargo.lockあり。git pullせず fetch して整理)。
1) audiocafe-tokyo-rust: PORTING.md 末尾の「2026-11-15 到達点」を読む。sonic切替は完了・本番反映済み。残りは cron.rs / scraper.rs の parse_secure 化(実測で効く所から)と表示速度の実測。
2) aruaru-IME: v0.2.25で旧REST経路は削除済み。Windows実アプリでの入力通し確認(管理者権限のPowerShellで install-uninstall-test.ps1 相当を再実行)、Android実機の確認(端末のPlay Protect画面で「インストールする」を押す)。
方針: REST全廃(Connect/gRPC)、JSONはRS-JSON。チャットは日本語のみ。VPSでビルドしない(WSLビルド→scp→バックアップ→入れ替え→確認→失敗時ロールバック)。
```

### English
- **Status**: Cache JSON is now read with `rust_json::parse_secure_sonic` (16 MiB / depth 32 / duplicate keys rejected) into `sonic_rs::Value` (`a949306`). Output is byte-identical to the old implementation on synthetic data; `cargo test` passes (15); deployed to production (`/root/audiocafe-tokyo-rust`, WSL build then scp) with 7 pages (`/ /aruaru /aruaru-lady /rakuten-mobile /discover /summary /healthz`) byte-identical before/after. Rollback binary: `target/release/audiocafe-tokyo-server.before-sonic-20261109`.
- **REST abolition**: zero own APIs (all routes are display pages; exceptions only).
- **Open**: `cron.rs` / `scraper.rs` still use `parse_strict` + `serde_json` (small writes). Rendering speed was not measured. The old VPS worktree `/root/repository/atr-sonic` (branch `sonic-switch-20261016`) is obsolete but left in place.
- **Pitfalls**: Git Bash rewrites `/mnt/...`, so call WSL from PowerShell. Never build on the VPS (the WSL build uses glibc symbols up to 2.38 and was verified on the 2.39 production host).
- **Separate item (aruaru-IME v0.2.24-0.2.25)**: the Windows installer was tested unattended with administrator rights: install, engine start (127.0.0.1:4660), new route `POST /aruaru_ime.v1.Ime/Convert` 200, uninstall (0 files left, CLSID removed) - at v0.2.24, when the legacy routes were still served. The TSF DLL calls only the new routes (checked in code). **Open**: end-to-end typing in a real app (Notepad etc.), visual check of the candidate window / context menu, `components` (Qwen etc.) install, v0.2.24 on the Android device (stopped at the Play Protect dialog; owned by `rest-android`). Test files: `F:\_gen\ime-test` (`run.ps1`, `result.txt`).

### Resume message (paste as is)
```
Repos to resume: F:\_atr (audiocafe-tokyo-rust, GitHub aon-co-jp/audiocafe-tokyo-rust) and F:\aruaru-IME (separate item; local clone is ahead 1 / behind 3 with an uncommitted Cargo.lock - fetch and reconcile, do not git pull).
1) audiocafe-tokyo-rust: read "2026-11-15 到達点" at the end of PORTING.md. The sonic switch is done and deployed. Remaining: move cron.rs / scraper.rs to parse_secure (where measurements show a gain) and measure rendering speed.
2) aruaru-IME: v0.2.25 removed the legacy REST routes. Remaining: end-to-end typing in a real Windows app (rerun an install/uninstall test from an elevated PowerShell) and the Android device check (tap "Install" on the Play Protect dialog on the phone).
Policy: REST abolished (Connect/gRPC), JSON via RS-JSON. Chat in Japanese only. Never build on the VPS (WSL build -> scp -> backup -> swap -> verify -> roll back on failure).
```

## 2026-11-26 Rust化: 旧PHPの多言語ページを移植 / Rustify: legacy PHP multilingual pages ported
**日本語**: 全リポジトリのRust化(`runo/RUSTIFY-INVENTORY.md`)の優先1として、PHP版で動いていた `/aruaru/`・`/aruaru-lady/`・`/rakuten-mobile/` の `index-<言語>.php`(51ページ)を Rust へ移しました(`src/i18n_pages.rs`、本文は `templates/i18n/`、`be24174`)。本番で PHP 版と Rust 版の出力が**51ページすべてバイト一致**、存在しない言語は404。VPS のバイナリを入れ替え(旧版 `audiocafe-tokyo-server.before-i18n-20261126`)、`/root/open-web-server/domains.toml` の3つの経路を 4401(PHP)→4400(Rust)に切り替え(旧版 `domains.toml.before-i18n-20261126`)、公開URLで51ページ一致・PHP側にアクセスが来ないこと・他ドメイン200・エラー0を実測。**残るPHP**: トップの `/index.php`(8,382行)、残りの全部を受ける経路(`path_prefix` なし→4401)、毎朝の `aruaru/cron.php`(技術ランキング・学習価格)と `aruaru-lady/cron.php`(キャバ系ランキング)。
**English**: As priority 1 of the repo-wide Rust migration (`runo/RUSTIFY-INVENTORY.md`), the 51 `index-<lang>.php` pages under `/aruaru/`, `/aruaru-lady/` and `/rakuten-mobile/` moved from PHP to Rust (`src/i18n_pages.rs`, bodies in `templates/i18n/`, `be24174`). In production the Rust output is **byte-identical to PHP for all 51 pages**; unknown languages return 404. The VPS binary was swapped (old: `audiocafe-tokyo-server.before-i18n-20261126`) and three routes in `/root/open-web-server/domains.toml` moved from 4401 (PHP) to 4400 (Rust) (old: `domains.toml.before-i18n-20261126`). Measured on the public URLs: 51 pages identical, no hits reach PHP, other domains 200, no errors. **PHP still left**: the top `/index.php` (8,382 lines), the catch-all route (no `path_prefix` → 4401), and the daily `aruaru/cron.php` (tech ranking, learning prices) and `aruaru-lady/cron.php` (club rankings).

## 2026-11-26 Rust化の再開用メモ / Rustify resume memo
**日本語**: 到達点=一覧 `runo/RUSTIFY-INVENTORY.md`(102リポジトリ)作成、audiocafe.tokyo の多言語ページ51本を Rust へ移植し本番切替(audiocafe-tokyo-rust `be24174`、PHP版とバイト一致、PHPへのアクセス0)。未了=audiocafe.tokyo のトップ `/index.php`(8,382行)・残り全部を受ける経路(4401)・`aruaru/cron.php`・`aruaru-lady/cron.php`、その後は一覧の優先2以降(old.aon.tokyo・aruaru-db-archive の稼働確認、ネットワークに出る Python)。PHPサービスは移植が済むまで止めない。
**再開用メッセージ(そのまま貼り付け)**: 前の続きです。`F:\runo\RUSTIFY-INVENTORY.md` と audiocafe-tokyo-rust の PORTING.md 末尾を読んでから、残りの PHP(トップ `/index.php`・4401 の残り経路・2つの cron.php)を Rust へ移し、PHP版と同じ出力を実測してから本番を切り替え(バックアップ付き、`vps-build.sh`+`check-glibc.sh`)、確認なしで一覧の次へ進んでください。決まり: 本物で確認してから完了、秘密は書かない、新しいRESTは作らない、返答は日本語のみ。
**English**: Reached: the inventory `runo/RUSTIFY-INVENTORY.md` (102 repos); 51 audiocafe.tokyo multilingual pages ported to Rust and switched in production (audiocafe-tokyo-rust `be24174`, byte-identical, no PHP hits). Open: the top `/index.php`, the catch-all route (4401), `aruaru/cron.php` and `aruaru-lady/cron.php`, then inventory priority 2 onward. Keep the PHP services running until ported. Resume: read the inventory and the end of audiocafe-tokyo-rust's PORTING.md, port the remaining PHP, verify identical output, switch production with backups, and continue down the list without asking.

## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.
## 2026-11-27 静的ファイルの Rust 移植(本番切替済み) / Static files ported to Rust (live)
**日本語**: 旧PHP(4401)が配っていた静的ファイル(analog-amp・streaming-amp・top・world・manual・cancer・images・video・mono-sub-out)を `src/static_files.rs` で配るようにした。配るのは決めたフォルダーの決めた拡張子だけで、ドット始まり・`~`・`.php`・`..` は 404。動画は Range(206)に対応した(PHPは非対応で全量を送っていた)。本番で156ファイルがPHP版とバイト一致し、フォルダーの入口と日本語名も一致した。open-web-server の `domains.toml` に9つの入口を足した(バックアップは `domains.toml.before-static-20261127`、旧バイナリは `audiocafe-tokyo-server.before-static-20261127`)。公開URLへの要求はPHPへ届いていない(実測)。`top/contact.php` は読み込む部品が無く壊れていたうえ、どこからもリンクされていないため移植せず、404にした。**注意(所有者の判断待ち)**: `top/` の履歴書・職歴書(pdf・xlsx)は、以前と同じく公開のまま。**残り**: トップの `/index.php`(8,382行)、その他の入口(catch-all)、`cron.php` 2本。
**English**: Static files formerly served by the PHP server (4401) now come from `src/static_files.rs`. Only allow-listed folders and extensions are served; dotfiles, `~`, `.php` and `..` return 404. Video supports Range (206). In production 156 files are byte-identical to PHP. Nine prefixes were added to `domains.toml` (backups `*.before-static-20261127`). Public requests no longer reach PHP (measured). The broken, unlinked `top/contact.php` was not ported and now returns 404. **Owner decision pending**: the CV/résumé files in `top/` stay public, as before. **Left**: `/index.php`, the remaining catch-all, and the two `cron.php` jobs.

## 2026-11-27 aruaru-lady の cron を Rust へ(本番切替済み) / aruaru-lady cron ported to Rust (live)
**日本語**: 旧 `aruaru-lady/cron.php`(`--cron-all`、キャバクラ・熟女キャバ・TVチャットレディ2種のランキング)を `src/lady_cron.rs`(`--cron-lady <出力先>`)へ移した。固定の一覧は PHP の master_pool から項目の順番ごと書き出して `data/lady/*.json` に置き、週・日ごとの種による並べ替えと PHP と同じ JSON の書き方(4スペース、`/` は `\/`)を再現した。試験: PHP 8.3 で5つの種から作った結果(`tests/fixtures/lady-expected.txt`)と1文字単位で一致。本番: 同時刻に作った4ファイルが PHP 版と完全一致(更新時刻も含む)。毎朝の `audiocafe-cron-php.service` は、ドロップイン `20-rust-lady.conf` で aruaru-lady 分だけ Rust に置き換え、成功を確認した(戻すときはこのファイルを消す。旧ファイルは `*.before-rs-20261127`、旧バイナリは `*.before-lady-20261127`)。**残り**: `aruaru/cron.php`(`--cron-tech`: 技術ランキング・学習価格・AI学習コメント・aruaru-llm への学習)、トップの `/index.php`、その他の入口(catch-all)。
**English**: The legacy `aruaru-lady/cron.php` (four rankings) is now `src/lady_cron.rs` (`--cron-lady <dir>`). The fixed lists were exported from PHP with key order kept (`data/lady/*.json`), and the seeded sorting and PHP's pretty JSON format are reproduced. Tests match PHP 8.3 output character for character for 5 seeds. In production, the four files built at the same time are identical to PHP's, timestamps included. The morning `audiocafe-cron-php.service` now runs the Rust step through the drop-in `20-rust-lady.conf` (delete it to roll back); a run succeeded. **Left**: `aruaru/cron.php` (`--cron-tech`), the top `/index.php` and the catch-all.

## 2026-11-27 aruaru の毎朝の処理(--cron-tech)を Rust へ(本番切替済み) / aruaru morning job (--cron-tech) ported to Rust (live)
**日本語**: 旧 `aruaru/cron.php`(技術ランキング・学習価格・AI学習リンク・価格訂正・aruaru-llm への学習)を `src/tech_cron.rs`(`--cron-tech <dir>`)へ移した。ベースラインは PHP から書き出した `data/tech/baseline.json`。JSON は PHP の整形(4桁字下げ・`\/`・キー順・空は`[]`)を自前で再現。aruaru-llm は版なし `/aruaru_llm.Llm/` を先に試し、404 なら旧 `.v1` へ。比較: VPS で外部取得7件を録画し(`TECH_FIX`)、同じ入力で PHP と Rust を動かすと3つのキャッシュ・ログが一致、画面表示は試験フォルダーのパスだけ違った(第三者のページは録画のみでコミットしない)。AI の部分は出力が毎回変わるため、本番で通しを確認。本番: `audiocafe-cron-php.service` の drop-in `20-rust-lady.conf` で PHP を Rust(`target/release/audiocafe-tokyo-cron`)に置き換え。戻し方は `/root/20-rust-lady.conf.before-tech-20261127` を戻して daemon-reload、キャッシュの控えは `/root/aruaru-cache-before-tech-20261127/`。トップの `/index.php` と catch-all は**PHPのまま**(ユーザー判断)。**判明**: 本番 aruaru-llm は版なしのみ(`.v1` は404)で、PHP版は最近ずっとAI学習・KnowledgeAdd が0件だった。Rust版は版なしで実際に応答を得る。
**English**: The legacy `aruaru/cron.php` (tech ranking, learning prices, AI learning links, price fixes, teaching aruaru-llm) is now `src/tech_cron.rs` (`--cron-tech <dir>`). The baseline was exported from PHP into `data/tech/baseline.json`; PHP's pretty JSON is reproduced exactly. aruaru-llm is called on the versionless `/aruaru_llm.Llm/` first, falling back to `.v1` on 404. With 7 recorded external responses (`TECH_FIX`), PHP and Rust produced identical caches and logs; stdout differed only in the test folder path (third-party pages are not committed). The AI part is non-deterministic and was verified live. Production: the drop-in `20-rust-lady.conf` now runs the Rust binary instead of PHP; roll back by restoring `/root/20-rust-lady.conf.before-tech-20261127` and daemon-reload; cache backups are in `/root/aruaru-cache-before-tech-20261127/`. The top `/index.php` and the catch-all **stay PHP** (user decision). **Found**: production aruaru-llm now serves only the versionless path (`.v1` returns 404), so the PHP job had been producing 0 AI updates and 0 KnowledgeAdd calls; the Rust job gets real answers.

## 2026-11-28 --cron-tech の中身を PHP 版と突き合わせ / --cron-tech output content compared with PHP
**日本語**: VPS の `/root/cmp-tech-20261128/{php,rs}/` に本番 `aruaru/` を複製し(PHP側は `rakuten-mobile/` も必要)、`ARUARU_LLM_URL=off` で Rust 版(08:35:22)→PHP 版(08:35:38)を各1回、一時フォルダーへ出力(本番キャッシュ・タイマー・サービスは無変更、外部取得は各1回)。結果: `ai-tech-ranking-cache.json`(言語78・FW80・DB80 の計238件)、`aruaru-learning-prices-cache.json`、`aruaru-tech-learning-ai-cache.json`、親フォルダーへの複製2つが、**時刻の欄(`updated_at`・`ranking_meta.fetched_at`)以外すべて一致**(バイト数も同じ、不一致0件、修正不要)。ログも時刻以外同じ。未比較: AI学習コメントと aruaru-llm への学習(毎回出力が変わり、知識を増やす副作用があるため今回は止めた)。
**English**: Production `aruaru/` was copied into `/root/cmp-tech-20261128/{php,rs}/` on the VPS (PHP also needs `rakuten-mobile/`), and with `ARUARU_LLM_URL=off` the Rust job (08:35:22) and then the PHP job (08:35:38) each ran once into the temp folders (production caches, timer and service untouched; one external crawl each). Result: `ai-tech-ranking-cache.json` (78 languages, 80 frameworks, 80 databases = 238 items), `aruaru-learning-prices-cache.json`, `aruaru-tech-learning-ai-cache.json` and the two parent-folder copies are **identical except the time fields** (`updated_at`, `ranking_meta.fetched_at`); same byte sizes, 0 mismatches, no fix needed. Logs match except times. Not compared: the AI learning comments and teaching aruaru-llm (non-deterministic and has side effects, so disabled for this run).

## 2026-11-28 url 2.5.9 (RUSTSEC-2026-0592)
**日本語**: Cargo.lock の url を 2.5.8→2.5.9 に更新(API変更なし)。テスト成功。VPSは再ビルド未実施。
**English**: Bumped url 2.5.8 to 2.5.9 in Cargo.lock (no API change). Tests pass. VPS not rebuilt yet.

## 2026-11-28 REST風ルート4本の撤去
**日本語**: `/:dir/:file`・`/:a`・`/:a/:b/:c`・`/:a/:b/:c/:d` を消し、RPoem の `Router::fallback` で同じ内容を配る(2段=多言語ページ→静的、1・3・4段=静的、5段以上=404)。手元で実測: 多言語ページ200・無い言語404・静的200・5段404・/help 200・POSTは404。本番VPSは未反映。
**English**: Removed the four REST-style path-parameter routes and serve the same content through RPoem `Router::fallback` (2 segments: i18n page then static; 1/3/4: static; 5+: 404). Measured locally: i18n 200, unknown language 404, static 200, 5 segments 404, /help 200, POST 404. Not yet deployed to the VPS.

## 2026-11-28 --cron-tech の AI 学習部分を実行して比較 / AI learning part run and compared
**日本語**: 教える内容は学習サービスの公開料金と「料金を推測しない」規則だけで、個人情報は含まないことをコードで確認したうえで、aruaru-llm を有効にして VPS の `/root/cmp-ai-20261128/{rs,php}/` で各1回実行した(本番は無変更)。Rust 版: 1401秒、AI学習リンク40件更新、aruaru-llm へ4件学習、価格訂正0件。PHP 版: 10秒、更新0件・学習0件(呼び先の旧 `.v1` が本番 aruaru-llm に無いため。既知)。153件中、変わった40件はすべて項目の組がPHP版の形と同じで、meta の項目も同じ。中身(リンク・説明)はAIの答えなので毎回違い、件ごとの一致比較は対象外。**結論**: AI 部分は Rust 版だけが実際に動いており、置き換えで改善している。
**English**: The code was checked first: only public learning-service prices and a "never guess prices" rule are taught, with no personal data. With aruaru-llm enabled, each job ran once in `/root/cmp-ai-20261128/{rs,php}/` (production untouched). Rust: 1401 s, 40 AI learning entries updated, 4 facts taught, 0 price fixes. PHP: 10 s, 0 updated, 0 taught (it calls the old `.v1` path that production aruaru-llm no longer serves; known). All 40 changed entries of 153 have the same field set as PHP's shape, and the meta fields match. The content (links, descriptions) comes from the AI and differs each run, so it is not compared item by item. **Conclusion**: only the Rust job actually performs the AI part, so the switch is an improvement.

## 2026-11-30 本番反映: 路径パラメーター経路の廃止(fallback化) / Deployed: path-parameter routes replaced by fallback
**日本語**: `babe5ec`(RPoem `13f431a` の `Router::fallback`)を含む `feefd10` を Ubuntu-24.04 で作り(glibc 2.38、検査OK)、本番を入れ替えた(旧版 `audiocafe-tokyo-server.before-fallback-20261130`)。実測: `/` 200、`/aruaru/index-ar.php` 200、不明言語 `/aruaru/index-xx.php` 404、エラーログ0。Rust本体は5段のパスに404を返す(127.0.0.1:4400で確認)。公開URLで200になるのは前面サーバーが別の受け口へ回すためで、今回の変更とは無関係。
**English**: Built `feefd10` (including `babe5ec`, which uses RPoem `13f431a` `Router::fallback`) in Ubuntu-24.04 (glibc 2.38, check OK) and swapped production (old binary `audiocafe-tokyo-server.before-fallback-20261130`). Measured: `/` 200, `/aruaru/index-ar.php` 200, unknown language 404, no error log. The Rust server itself returns 404 for a 5-segment path (checked on 127.0.0.1:4400); the public 200 comes from the front server routing it to another backend, unrelated to this change.

## 2026-12-02 nevico.jp(audiocafe.tokyo と aruaru.tokyo の融合) / nevico.jp (audiocafe.tokyo + aruaru.tokyo fused)
**日本語**: ユーザー指示で nevico.jp を新設。同じプログラム(audiocafe-tokyo-server)が 127.0.0.1:4402 でも待ち受け(`src/nevico.rs`)、open-web-server の `domains.toml` で `nevico.jp`・`www.nevico.jp` をそこへ振り分ける。
- トップ `/` = audiocafe.tokyo のトップ(**ロゴの文字だけ nevico.jp**、グラデーション・キャンバスはそのまま)+ aruaru.tokyo のトップから**重ならない部分だけ**(`<section class="nevico-aruaru">`、aruaru 側の `<style>` は `@scope` で中だけに効かせる)。
- 重複の判定: 同じ YouTube 動画ID、同じ文書(タグの境目の断片が既に出ていて、新しい文が20文字未満)。既出の動画のかたまりは、新しい文が題名程度(120文字未満)なら除く。aruaru 内の重複も除く。
- 他のパス: audiocafe.tokyo を先に、404 なら aruaru.tokyo。`/index.php` は旧PHP(4401)。
- **自動同期**: コピーは持たず毎回元から取る(トップだけ5分保存)。両サイトを変えれば最大5分で nevico.jp に反映される。
- 実測(本番データ): 動画は両サイトの合計182本すべてが残り重複0、消えたのは既出動画の題名だけ。融合は約0.3秒。本番で nevico.jp/www.nevico.jp 200、`/aruaru`・`/index.php`・aruaru 専用の `/open-aruaru-runo-iLumi`・`/style.css`・動画も 200、他サイトも 200・エラー0。ブラウザで白画面なし・ロゴ nevico.jp を確認。旧バイナリ `target/release/audiocafe-tokyo-server.before-nevico-20261202`、`domains.toml.before-nevico-20261202`。
- **未了**: nevico.jp の DNS が未設定(どこからも名前解決できない)。所有者がドメインの DNS に `nevico.jp` と `www.nevico.jp` の A レコード `160.251.237.162` を登録すれば、VPS のタイマー `nevico-cert-wait.timer`(10分ごと、正本 `runo/tools/nevico-cert-wait.*`)が証明書を自動取得し HTTPS が有効になる。aruaru 側のスクリプトが除いた要素を探す場合は `getElementById(..)?.addEventListener` に直して止まらないようにした(代入の形は対象外)。

**English**: New site nevico.jp at the user's request. The same program listens on 127.0.0.1:4402 (`src/nevico.rs`), and open-web-server's `domains.toml` routes `nevico.jp` and `www.nevico.jp` there.
- `/` = the audiocafe.tokyo top page (**only the logo text becomes nevico.jp**; gradient and canvas unchanged) plus **only the non-overlapping parts** of the aruaru.tokyo top page (`<section class="nevico-aruaru">`; aruaru's `<style>` is limited to it with `@scope`).
- Duplicates: same YouTube video ID, or the same document (all tag-boundary fragments already shown, under 20 new characters). Blocks whose videos are all already shown are dropped when their new text is title-sized (under 120 characters). Duplicates inside aruaru are removed too.
- Other paths: audiocafe.tokyo first, aruaru.tokyo on 404; `/index.php` goes to the legacy PHP (4401).
- **Automatic sync**: no copy is stored; content is fetched from the origin each time (top page cached 5 minutes), so changes to either site reach nevico.jp within 5 minutes.
- Measured on production data: all 182 unique videos of both sites remain with zero duplicates; only titles of already-shown videos were dropped; fusion takes about 0.3 s. In production nevico.jp/www.nevico.jp, `/aruaru`, `/index.php`, aruaru-only paths and assets return 200; other sites 200, no errors; browser check: no white screen, logo nevico.jp. Rollback: `audiocafe-tokyo-server.before-nevico-20261202`, `domains.toml.before-nevico-20261202`.
- **Open**: nevico.jp has no DNS yet. Once the owner adds A records `nevico.jp` and `www.nevico.jp` -> `160.251.237.162`, the VPS timer `nevico-cert-wait.timer` (every 10 minutes; source `runo/tools/nevico-cert-wait.*`) issues the certificate and HTTPS goes live.

## 2026-12-12 audiocafe-tokyo-rust: 旧 `.v1` の予備経路を削除 / dropped the `.v1` fallback
**日本語**: 本番の aruaru-llm は版なし `aruaru_llm.Llm/Generate` が 400(到達)、旧 `.v1` が 404、aruaru-llm のコードにも `.v1` は無いため、`src/tech_cron.rs` の旧名への切り替えを削除(`cargo check` 成功)。**未了**: 本番バイナリの入れ替え(挙動は変わらない)。手元の `Cargo.lock` に別の未コミット変更があり、コミットしていない。
**English**: In production aruaru-llm answers 400 on versionless `aruaru_llm.Llm/Generate` and 404 on old `.v1`, and its code has no `.v1`, so the fallback in `src/tech_cron.rs` was removed (`cargo check` passes). **Open**: swapping the production binary (behaviour unchanged). A separate uncommitted `Cargo.lock` change in the local clone was not committed.

## audiocafe-tokyo-rust — migration checklist / 移行時の確認

Follow the Ameblo link below GitHub and return to the homepage. Check that video links still open the same entries.

GitHub 直下の Ameblo リンクからトップページに戻り、動画リンクが引き続き同じ項目を開くことを確認します。

Record the revision, environment, expected and actual results. / 対象コミット、環境、期待値、実測値を記録します。


## Site notice change / サイト案内の変更

**日本語:** 両サイトの検索欄の直下に、フルリモート希望の就職活動案内を追加。履歴書・職歴書のPDF/Excelは書類名をリンク表示し、URL文字列は本文に出さない。

**English:** Added a full-remote job-seeking notice immediately below both site search bars. Resume/work-history PDF and Excel files are linked by document labels; raw URLs are not rendered in the page text.

## Recommended audio videos / おすすめオーディオ動画

Homepage videos use lazy inline YouTube playback from their thumbnails. Facebook links are text-only. Keep the KRS, Kyoto 400 kg speaker and ACAPELLA titles paired with their supplied video IDs. Verify all thumbnails and click-to-play behavior at mobile and desktop widths.
