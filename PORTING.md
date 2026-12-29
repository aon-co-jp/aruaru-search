
## 2026-11-04 依存更新 / Dependency update
- reqwest 0.12→0.13（TLS機能名は`rustls-tls`→`rustls`）。ビルド・テスト44件成功。`.deps/`配下の他リポジトリ由来の遅れ（bincode/russh/rand等）と、修正版の無いrsa（RUSTSEC-2023-0071）は各リポジトリ側の対応待ち。
- reqwest 0.12→0.13 (TLS feature renamed `rustls-tls`→`rustls`). Build and 44 tests pass. Gaps inside `.deps/` (bincode, russh, rand...) and rsa (RUSTSEC-2023-0071, no fix) belong to the upstream repos.

## API 方針: REST 全廃・gRPC / Connect へ (2026-11-04)

### 日本語
- **REST は全廃する。新しい API は REST で作らない。** ブラウザや `curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`、本文は JSON)、サービス間は **gRPC / gRPC-web**(RPoem の管理API `open_runo.admin.v1.Admin` と同じ流儀)。ストリーミングは、必要になってから。
- **既存の REST は、触るときに順に移す。** 移したら旧 REST の経路は消す。移行が終わるまで残るが、**新規には追加しない**。
- **JSON は RJSON に統一**する(読み込みは `from_str_secure` / `parse_secure` でサイズ・深さ・重複キーの上限つき、書き出しは `rjson::fast`)。ブラウザの WASM に `prost` は入れない(サイズが増えるため)。
- **例外(自分たちの API ではなく、相手の規格が決めているもの)**: ACME、OAuth/OIDC のコールバック、第三者(GitHub など)からの Webhook、ヘルスチェック、静的ファイル配信、OTLP など。これらは規格どおりの HTTP を受ける。
- 参考実装: `RPoem`(`open_runo.admin.v1.Admin`)、`open-easy-web`(`server/src/connect.rs`、`proto/open_easy_web/admin/v1/admin.proto`)。
- ※ このリポジトリのコードが既に方針どおりかどうかは、各リポジトリの現状による。この節は方針の記録であり、コードの変更を意味しない。

### English
- **REST is being abolished. New APIs are not built as REST.** APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`, JSON body); service-to-service calls use **gRPC / gRPC-web** (the same style as RPoem's admin API `open_runo.admin.v1.Admin`). Streaming only when it is actually needed.
- **Existing REST endpoints are migrated one by one, when they are touched.** The old REST route is removed once migrated. Until migration is finished they remain, but **no new ones are added**.
- **JSON is unified on RJSON**: reading with `from_str_secure` / `parse_secure` (size, depth and duplicate-key limits), writing with `rjson::fast`. `prost` is not put into browser WASM (it would grow the binary).
- **Exceptions (shapes dictated by someone else's standard, not our own API)**: ACME, OAuth/OIDC callbacks, webhooks from third parties (e.g. GitHub), health checks, static file serving, OTLP, and so on. These accept plain HTTP as the standard requires.
- Reference implementations: `RPoem` (`open_runo.admin.v1.Admin`) and `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Note: whether the code in a given repository already follows this policy depends on that repository. This section records the policy; it does not mean the code has been changed.

### Deutsch (KI-Übersetzung, redaktionell überarbeitet; noch nicht von Muttersprachlern geprüft)
- **REST wird vollständig abgeschafft; neue APIs entstehen nicht mehr als REST.** APIs, die aus dem Browser oder per `curl` aufgerufen werden, verwenden **unäre Connect-Aufrufe** (`POST /<Paket>.<Service>/<Methode>`, `content-type: application/json`, JSON-Body). Zwischen Diensten kommen **gRPC bzw. gRPC-web** zum Einsatz, im selben Stil wie die Admin-API von RPoem (`open_runo.admin.v1.Admin`). Streaming wird erst ergänzt, wenn es tatsächlich gebraucht wird.
- **Bestehende REST-Endpunkte werden schrittweise umgestellt, und zwar immer dann, wenn man ohnehin an ihnen arbeitet.** Sobald ein Endpunkt umgestellt ist, wird die alte REST-Route entfernt. Bis zum Abschluss der Migration bleiben die übrigen bestehen, es werden aber **keine neuen mehr hinzugefügt**.
- **JSON wird einheitlich über RJSON verarbeitet**: Gelesen wird mit `from_str_secure` bzw. `parse_secure` (mit Obergrenzen für Größe, Verschachtelungstiefe und doppelte Schlüssel), geschrieben mit `rjson::fast`. `prost` wird nicht in das Browser-WASM aufgenommen, da es die Datei vergrößern würde.
- **Ausnahmen (Schnittstellen, deren Form ein fremder Standard vorgibt und die nicht zu unserer eigenen API gehören)**: ACME, OAuth/OIDC-Callbacks, Webhooks von Drittanbietern (z. B. GitHub), Health-Checks, die Auslieferung statischer Dateien, OTLP und Ähnliches. Diese nehmen, wie vom jeweiligen Standard verlangt, gewöhnliches HTTP entgegen.
- Referenzimplementierungen: `RPoem` (`open_runo.admin.v1.Admin`) und `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Hinweis: Ob der Code eines einzelnen Repositorys diese Richtlinie bereits erfüllt, hängt vom jeweiligen Repository ab. Dieser Abschnitt dokumentiert lediglich die Richtlinie; er besagt nicht, dass der Code schon angepasst wurde.

### Русский (перевод выполнен с помощью ИИ и отредактирован; носителями языка пока не проверен)
- **От REST мы полностью отказываемся; новые API больше не создаются в стиле REST.** API, к которым обращаются из браузера или через `curl`, используют **унарные вызовы Connect** (`POST /<пакет>.<Service>/<Method>`, `content-type: application/json`, тело запроса — JSON). Для взаимодействия между сервисами применяются **gRPC и gRPC-web** — в том же стиле, что и административный API RPoem (`open_runo.admin.v1.Admin`). Потоковая передача данных добавляется лишь тогда, когда в ней действительно возникает необходимость.
- **Существующие REST-эндпоинты переводятся поэтапно — по мере того, как с ними приходится работать.** После перевода старый REST-маршрут удаляется. Пока миграция не завершена, оставшиеся эндпоинты сохраняются, но **новые не добавляются**.
- **Работа с JSON унифицирована на основе RJSON**: чтение — через `from_str_secure` или `parse_secure` (с ограничениями на размер, глубину вложенности и повторяющиеся ключи), запись — через `rjson::fast`. `prost` в браузерный WASM не включается, поскольку это увеличило бы размер файла.
- **Исключения (интерфейсы, форму которых определяет чужой стандарт, а не наш собственный API)**: ACME, обратные вызовы OAuth/OIDC, вебхуки сторонних сервисов (например, GitHub), проверки работоспособности, раздача статических файлов, OTLP и тому подобное. Такие интерфейсы принимают обычный HTTP, как того требует соответствующий стандарт.
- Эталонные реализации: `RPoem` (`open_runo.admin.v1.Admin`) и `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Примечание: соответствует ли код конкретного репозитория этой политике, зависит от самого репозитория. Данный раздел лишь фиксирует политику и не означает, что код уже изменён.

## 2026-11-04 REST から Connect へ / REST → Connect
- 新設 `src/connect.rs`（`aruaru_search.v1.Search/{Search,MediaSearch,Engines,Health}`, `Admin/SelfCheck`）。JSON は RJSON（`from_str_secure`、64KiB・深さ・重複キー上限、`rjson::fast`）。`deps.lock` に RJSON を追加。`/v1/health`・`/v1/engines`・`/admin/selfcheck` は削除。`/v1/search`・`/v1/media-search` は呼び出し側（aruaru-llm `web_search.rs`、open-english `news_qa.rs`、open-upstream-watch `services.rs`）の移行まで互換で残す（移行後に削除）。画面は Connect 呼び出しへ。
- Added `src/connect.rs` (Connect unary API); removed `/v1/health`, `/v1/engines`, `/admin/selfcheck`; `/v1/search` and `/v1/media-search` stay as time-limited compat until the three callers migrate. UI now calls Connect.
- **デプロイ注意**: VPS 反映で `/v1/health` 等を叩く監視があれば `Search/Health` へ。
- 追記(同日): 呼び出し側3つ(aruaru-llm / open-english / open-upstream-watch)をConnectへ移し、`/v1/search`・`/v1/media-search`も削除。**デプロイ順: 先にaruaru-search、その後に呼び出し側**。

- 追記(2026-11-05): **VPS 反映済み**(`38d6e3a`)。呼び出し元の洗い出しの結果、未移行だった realdata.pro(`schema.rs` の `/v1/health` → `Search/Health`)と `audiocafe-tokyo-rust` の `diet_crawl.py`(`/v1/search` → `Search/Search`)も Connect(POST、RJSON)へ。aruaru-llm への呼び出しは `Llm/Rerank`・`Llm/ChatProvidersCompletePriority`。外部から来る JSON(archive.org・検索元API・aruaru-llm の応答)は `from_str_secure` で読む。
- Added (2026-11-05): deployed to the VPS (`38d6e3a`); remaining callers (realdata.pro health, diet_crawl.py) moved to Connect (POST, RJSON); external JSON is read with `from_str_secure`.

## 2026-11-06 休止からの自動再開 / Auto-resume from cooldown
- 実装は `src/search.rs`(`BlockKind`・`probe_engine`・`probe_due`・`Searcher::with_clock`)と `src/main.rs`(10秒ごとの探り)。設計・従来ロジックの調査結果は `CLAUDE.md`「休止からの自動再開」。
- 試験: `cargo test`(偽の時計+手元の模擬サーバーで、即復帰・指数バックオフ・理由の区別・別の検索元への切り替え)。
- 本番反映: Ubuntu-24.04(WSL、glibc 2.39)でリリースビルド → scp → `.bak-日付` を残して入れ替え → `systemctl restart aruaru-search` → `Search/Health` で確認。VPS ではビルドしない(メモリ 3.6GB)。
- English: cooled-down engines are now probed with a fixed harmless query when due; success recovers immediately, failure backs off exponentially (cooldown end is never extended). Reasons (rejected / rate_limited / network) get different cooldown lengths. `Health` shows `cooldown_reason`, `next_probe_secs`, `last_probe`.

## 2026-11-20 依存の脆弱性修正 / Dependency security fix
**日本語**: quinn-udp 0.5.16(RUSTSEC-2026-0538) を更新し、`cargo test --locked` が全件成功しました(本番反映は別途)。
**English**: Updated quinn-udp 0.5.16(RUSTSEC-2026-0538); `cargo test --locked` passes (production deploy is separate).

## 2026-11-22 完成 / Completion
**日本語**: 呼び出し元(realdata.pro の `Search/Health`、`diet_crawl.py` の `Search/Search`、aruaru-llm の `Llm/…`)も Connect へ。VPS 反映済み(realdata.pro・open-upstream-watch も入れ替え済み、旧バイナリは `.before-…`)。Baidu の `rev` を 2 に、`ok()` の二重変換を廃止(`d26a750`)。テスト 45 件成功。方針は POLICY.md。
**English**: Callers (realdata.pro `Search/Health`, `diet_crawl.py` `Search/Search`, aruaru-llm `Llm/…`) moved to Connect. Deployed on the VPS (realdata.pro and open-upstream-watch swapped too; old binaries kept as `.before-…`). Baidu `rev` raised to 2; `ok()` double conversion removed (`d26a750`). 45 tests pass. See POLICY.md.

## 2026-11-24 REST 全廃の最終確認 / Final check: REST is gone
**日本語**: aruaru-search 自身の経路は Connect(POST)と `GET /healthz`(ヘルスチェック、規格上の例外)のみ。画面(`web_index.html`)も Connect 呼び出し。残っていた呼び出し元 `maid-cafe-programming-school` の拡張機能(aruaru-llm の旧 REST、VPS では 404)も Connect へ移した。
**English**: aruaru-search itself serves only Connect (POST) plus `GET /healthz` (health-check exception); its web page also uses Connect. The last remaining caller, the `maid-cafe-programming-school` extension (aruaru-llm's old REST, 404 on the VPS), moved to Connect as well.

## 2026-11-24 完成の確認 / Completion check
**日本語**: VPS の経路を実測(`/v1/search`・`/v1/health` は404、`/healthz` は200、`Search/Health` は応答)。`cargo test` 50 件成功、拡張機能は `npm run compile` 成功。
**English**: Measured on the VPS (`/v1/search` and `/v1/health` return 404, `/healthz` 200, `Search/Health` answers). `cargo test`: 50 pass; the extension compiles via `npm run compile`.

## 2026-11-24 MediaSearch の探し直し / MediaSearch relaxation
**日本語**: `Search/MediaSearch` は、0件のときだけ助詞・冠詞を除き後ろの語から減らして最大3回探し直す(`archive_org::search_relaxed`、試験 51 件成功、VPS 反映済み)。拡張機能 v0.1.1 の既定の検索語 `lo-fi piano` は実測で 3 件(全て再生可能)。
**English**: When `Search/MediaSearch` finds nothing, it retries up to 3 times with stop words removed and trailing words dropped (`archive_org::search_relaxed`; 51 tests pass; deployed). The extension v0.1.1's default prompt `lo-fi piano` measured 3 playable hits.

## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.
## 0.2.0 research

調査は CLI 専用。GitHub は公開リポジトリを GraphQL で取得し、Google は保存済み結果を分析します。

Research runs only in the CLI. GitHub uses GraphQL for public repositories. Google analysis reads saved results. See [English](README.md) / [日本語](README.japan.md).

## スマホ計測と作業プログラム (2026-12-30) / Phone results and worker
- 日本語: Android(A78×4+A55×4、メモリー11.2GiB)で open-cpu を実測。NEON の RAID 用計算は1コアで約4.8倍、4コアが最速(23,686 MiB/s、内積33.4 GFLOP/s)で7コアは低下。スマホに任せる仕事は4本まで。処理の優先順は PC、スマホ、クラウド(重い仕事はスマホに回さない)。作業プログラムは aruaru-llm の `experiments/pyserver/worker.py`(軽い仕事のみ、https サーバー未公開)。
- English: open-cpu measured on an Android phone (4x A78 + 4x A55, 11.2 GiB). NEON GF math is about 4.8x faster on one core; 4 threads were fastest (23,686 MiB/s, dot 33.4 GFLOP/s), 7 were slower, so use at most 4 on the phone. Priority: PC, phone, cloud (no heavy jobs on phones). Worker: aruaru-llm `experiments/pyserver/worker.py` (light jobs only; no https server published yet).
