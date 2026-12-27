# aruaru-search

Rust 製の横断検索サービスとローカル検索 CLI です。設定、運用、移行履歴は[多言語の詳細資料](REFERENCE.md)を参照してください。

## ビルドと起動

```bash
bash scripts/fetch-deps.sh
cargo run --release
curl -X POST -H "content-type: application/json" -d '{"q":"山梨県 温泉","hl":"ja","n":10}' http://127.0.0.1:4610/aruaru_search.Search/Search
```

## 検索と調査

```bash
aruaru-search local ./src search
aruaru-search research
aruaru-search research links "rust search"
aruaru-search research github "search language:Rust"
aruaru-search research google-file results.json
```

- 通常のローカル検索は無料で、検索回数に上限はありません。表示は最大100件、対応するテキストの読み取りは1ファイルにつき最大2 MiBです。[ローカル検索](LOCAL-SEARCH.md)を参照してください。
- ウェブ検索にはサービスの制限と検索元の利用条件が適用されます。リンク生成はオフラインで行います。
- GitHub には認証済みの gh CLI が必要です。GraphQL で公開リポジトリを最大10件取得し、主な言語ごとに集計して残りの利用枠を表示します。[GitHub の制限](https://docs.github.com/en/graphql/overview/rate-limits-and-query-limits-for-the-graphql-api)を参照してください。
- Google は保存済みの Custom Search JSON 応答の先頭10件をオフラインでドメイン別に集計します。ファイルは最大2 MiBです。[Google](https://developers.google.com/custom-search/v1/overview) は新規受付を終了しています。集計は取得した範囲に限ります。

## License / ライセンス

MIT OR Apache-2.0
