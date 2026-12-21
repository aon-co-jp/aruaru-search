# PC内検索 / Local search

Windows では pl2pl Local Search からフォルダーを選択します。検索語は空白区切りの AND、本文は対応する UTF-8 ファイルの 2 MiB まで。上位 100 件を表示します。リンクと隠しドット名、target、node_modules は除外します。通知領域から終了できます。

Select a folder in pl2pl Local Search. All terms must match. Search covers filenames and supported UTF-8 text files up to 2 MiB. Results are limited to 100. Links, dot names, target and node_modules are skipped. Quit via the tray icon.

    aruaru-search local ./src search
    aruaru-search local --llm ./src search

open-cpu は内蔵です。AI 使用時は上位 15 件の名前と抜粋、検索語を 127.0.0.1:4600 の aruaru-llm に渡します。停止時は通常検索に戻ります。

open-cpu is linked into the worker. Optional AI ranking sends the query, names and excerpts of up to 15 matches to aruaru-llm at 127.0.0.1:4600. If unavailable, lexical search still works.
