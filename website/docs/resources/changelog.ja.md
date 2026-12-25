# 変更履歴

!!! info "情報"
    このページはプロジェクトの [`CHANGELOG.md`](https://github.com/Yamato-Security/suzaku/blob/main/CHANGELOG-Japanese.md) を反映したものです。ダウンロードは [リリースページ](https://github.com/Yamato-Security/suzaku/releases) をご覧ください。

## 3.2.1 [2026/12/26] - Christmas Release

**その他:**

- [sigma-rustをv0.7.5](https://github.com/Yamato-Security/sigma-rust/releases/tag/v0.7.5)に更新した。リテラル値を1文字ずつのワイルドカード照合を使わずに比較し、`contains`の値やキーワードのリストを1回の走査で検索する。検知結果は変わらない。CloudTrailのルールの多くのように値全体を比較するルールの速度は変わらない。 (#216) (@YamatoSecurity)

## 3.2.0 [2026/12/25] - Christmas Release

**バグ修正:**

- 入力ファイルやルールディレクトリが存在しない場合など、オプションのエラーで何も実行しなかったときも終了コードが0だったため、`suzaku ... && next-step` の後続の処理が実行されていた。このような場合は終了コード1を返すようにした。また、`aws-ct-metrics` と `aws-ct-summary` も、他のコマンドと同様に、出力ファイルが既に存在するかどうかをスキャン後ではなくスキャン前に確認するようにした。 (#165) (@and910805)
- どのイベントも該当しない時間範囲を指定すると、エラーを表示せずに空の結果を出力していた。`--time-offset` が0以下の場合、`--timeline-start` が `--timeline-end` より後の場合、`--time-offset` の開始時刻が `--timeline-end` より後の場合に、エラーを表示するようにした。 (#165) (@and910805)
- `suzaku --help | head -1` のように、読み取り側がパイプを先に閉じると、`suzaku` と `suzaku --help` がパニックすることがある問題を修正した。 (#165) (@and910805)
- GeoIP データベースが見つからない場合、出力プロファイルを読み込めない場合、指定したログソースに適用できるルールがない場合に終了コード1を返すようにした。プロファイルがないと `aws-ct-search` がパニックする問題も修正した。 (#210) (@YamatoSecurity)
- 相関ルールの形式や時間枠の指定に誤りがある場合や、参照先のベースルールがない場合に、スキャン前にエラーを表示するようにした。従来は有効なルールが0件でも正常終了することがあった。 (#210) (@YamatoSecurity)
- `-f` で指定したファイルを読み込めない場合に終了コード1を返すようにした。検索フィルターや正規表現の誤りも出力ファイルを開く前に検出するため、これらのエラーが発生しても `--clobber` の有無にかかわらず既存の結果が保持される。ディレクトリのスキャンでは従来どおり読み込めないファイルをスキップする。 (#210) (@YamatoSecurity)
- `--clobber` を指定せずに `aws-ct-metrics` または `aws-ct-summary` を実行し、スキャン中に別のプロセスが同名の出力ファイルを作成した場合に、終了コード1を返すようにした。 (#210) (@YamatoSecurity)
- `300000y` のように約26万年より前までさかのぼる `--time-offset` を指定すると、パニックしていた問題を修正した。このような場合はすべてのイベントを対象にする。 (#210) (@YamatoSecurity)
- 3.1.0以降、`aws-ct-timeline`、`azure-timeline`、`gws-timeline`、`aws-ct-search` の結果の先頭に、空の `# SPDX-License-Identifier` 列が余分に出力されていた。出力プロファイルの先頭にあるライセンスヘッダーを項目として読み込んでいたためである。プロファイル内の `#` で始まる行は読み飛ばすようにした。 (#215) (@YamatoSecurity)

**その他:**

- リリース用のZIPファイルを展開したときに、macOS版とLinux版のバイナリの実行権限が保持されるようにした。全プラットフォーム版をまとめたZIPファイルには、ルールのリポジトリ一式を1つだけ同梱するようにした。 (#209) (@YamatoSecurity)
- `aws-ct-metrics` と `aws-ct-summary` でGeoIP情報が正しく付加されることを確認する回帰テストを追加した。 (#211) (@and910805) (@YamatoSecurity)
- ParquetとArrow JSONを60.2.0に更新し、その他の依存クレートも更新した。DuckDB 2はLinux musl向けのリリースビルドでまだコンパイルできないため、内蔵のDuckDBは1.5.6のままとした。 (#214) (#215) (@YamatoSecurity)

## 3.1.1 [2026/12/12] - Winter Release

**バグ修正:**

- [sigma-rustをv0.7.4に更新](https://github.com/Yamato-Security/sigma-rust/releases/tag/v0.7.4)し、相関ルールの判定にスライディングウィンドウを採用した。例えば、同じIPアドレスからのコンソールログインが `12:04:58`、`12:04:59`、`12:05:00` に失敗した場合、従来は5分ごとの区切りをまたぐため見逃していたが、今回の修正で「Many Failed Logins」として検知できる。時間枠が5分の場合、ちょうど5分離れたイベントは同じ時間枠に含まれない。
- 件数の完全一致や上限を指定したルールでは、一連のイベント全体を対象に判定するようにした。短時間に4件のイベントが発生した場合、ちょうど3件を条件とするルールが最初の3件だけで誤検知することはなくなった。
- `generate: true` を指定した相関ルールで、時間枠の重なりによって同じイベントが複数の検知に含まれる場合、相関アラートはそれぞれ残し、元のイベントはタイムラインと集計で1件として扱うようにした。 (#208) (@YamatoSecurity)

## 3.1.0 [2026/12/12] - Winter Release

**バグ修正:**

- 相関ルールが`group-by`フィールドを無視していた。sigma-rust v0.7.1は`group_by`というキーしか読まず、ルールはSigmaの仕様どおり`group-by`と書いているため、すべての相関ルールが時間枠内の全ユーザー・全送信元IPのイベントをまとめて数えていた。例えば、3つの異なるIPアドレスからのコンソールログイン失敗3件で「Many Failed Logins」が発火し、3つのアドレスすべてが表示されていた。相関ルールは送信元IPやアクセスキーなどのグループごとに数えるようになった。`group-by`のフィールドがないイベント（`userIdentity.accessKeyId`のない匿名の呼び出しなど）は、その相関ルールの対象から外れる。相関ルールの結果は以前のバージョンと異なる場合がある。 (#207) (@YamatoSecurity)
- `temporal_ordered`の相関ルールが、手順が繰り返されると検知できなかった。後の手順の後に前の手順が再び一致すると時間枠全体が不一致とされていたため、1つのアクセスキーからの`GetCallerIdentity`、`ListBuckets`、もう一度の`GetCallerIdentity`で「S3 Enum After GetCallerIdentity」が発火しなかった。手順が順番どおりに現れれば一致するようになった。 (#207) (@YamatoSecurity)

**その他:**

- SuzakuのライセンスをGNU AGPLv3から[Reciprocal Public License 1.5 (RPL-1.5)](https://github.com/Yamato-Security/suzaku/blob/main/LICENSE.txt)に変更した。RPLは商用利用を認める一方、社内の業務での利用を含め、改変版をデプロイする場合は拡張部分のソースコードの公開を求める。社内での研究と個人的な利用はデプロイに当たらない。検知ルールは引き続きDetection Rule License (DRL) 1.1である。リリースパッケージに`LICENSE.txt`を同梱するようにした。 (#207) (@YamatoSecurity)
- sigma-rustをv0.7.1からv0.7.3に更新した。上記の修正に加えて、ルール作成者向けに`neq`フィールド修飾子と`re`の`i`・`m`・`s`サブ修飾子が使えるようになった。 (#207) (@YamatoSecurity)
- リリースに向けて`Cargo.lock`を更新した。宣言されているMSRV（`rust-version = "1.97.1"`）と互換性のある最新バージョンへ90パッケージを更新した。主なものは`sigma-rust` 0.7.1 → 0.7.3、`clap` 4.6.7 → 4.6.10、`zip` 9.1.2 → 9.9.0、`rustls` 0.23.46 → 0.23.49、`arrow` 58.4.1 → 58.4.2、`parquet` 59.3.2 → 59.3.3、`openssl` 0.10.81 → 0.10.82、および`serde_json`・`chrono`・`regex`である。`ureq`は3.5.0のままとした。3.6はTLSバックエンドを`ring`から`aws-lc-rs`に変更しており、muslのクロスビルドにCMakeが必要で、32ビット版とARM版のWindowsリリースターゲットでは未検証であるため。`comfy-table`は、`duckdb`が使う`arrow` 58が要求するため7.1.4のままである。`duckdb` 1.2、`maxminddb` 0.33、`parquet` 60への更新には`Cargo.toml`のバージョン指定の変更が必要である。 (#207) (@YamatoSecurity)

## 3.0.0 [2026/10/27] - Vulnpocalypse Release

> **リリースのハイライト:** [Eric Capuano](https://github.com/ecapuano)氏（`@ecapuano`、#194）の
> 貢献によりGoogle Workspace Reports APIログを分析できるようになり、
> [Fukusuke Takahashi](https://github.com/fukusuket)氏（`@fukusuket`、#204）の貢献により、
> AWS Management ConsoleからダウンロードしたCloudTrailイベント履歴のCSVを分析できるようになった。
> コンソールCSVは便利だが情報が欠落する要約形式であるため、完全な検知範囲を期待する場合は、
> 利用前にドキュメントの制限事項を確認すること。

**新機能:**

- AWSのコマンド（`aws-ct-timeline`・`aws-ct-summary`・`aws-ct-metrics`・`aws-ct-search`）で、AWS Management ConsoleからCSV形式でダウンロードしたCloudTrailのイベント履歴を読み込めるようにした。各行をCloudTrailのレコードに組み立て直す（`Event name` → `eventName`、`User name` → `userIdentity.userName`、`Resources` → `resources[]`、`Read-only` → 真偽値の`readOnly`など）ので、ルールやsummary・metricsコマンドはJSON入力と同じフィールド名を使う。空欄のセルはフィールドなしとして扱うため、`errorCode|exists`を条件とするルールは失敗した呼び出しと成功した呼び出しを正しく区別する（空文字列を入れると、失敗を探すルールはすべての呼び出しにマッチし、成功を探すルールはどれにもマッチしなくなる）。`root`には`userIdentity.type: Root`を補うので、rootの操作を検知するルールも動く。`aws-ct-summary`はARNが無い場合に`userIdentity.userName`で集計する。このフォールバックはJSON入力にも適用される。存在しないユーザーへの失敗した`ConsoleLogin`（`userName: HIDDEN_DUE_TO_SECURITY_REASONS`）のようにARNが無いイベントは、これまでサマリーから黙って除外されていたが、ユーザー名で集計されて表示されるようになる。CSVは各イベントの要約なので、次の情報は得られない。
  - `userIdentity.arn`/`type`/`accountId`/`principalId`、`errorMessage`、`requestParameters`、`responseElements`、`additionalEventData`が含まれない。これらを参照するルール（CloudTrailルール796本のうち約22本。ログイン失敗やMFAなしのログインなど、コンソールログイン系のルールを含む）はマッチせず、タイムラインの`UserARN`・`UserAccountID`・`UserPrincipalID`・`ErrorMessage`列は空になる（`UserType`もroot以外は空）。
  - `aws-ct-summary`はユーザー名で集計し、ロールの場合はそれがセッション名なので、同じセッション名を使う別のロールは1つのプリンシパルとして数えられる。ユーザー名が無い行（AWSのサービスがユーザーに代わって行う呼び出しなど）は除外されるため、同じ期間のJSONとは件数が異なることがある。列名は`UserARN`のままとし、名前で集計したイベントの件数を注意として表示する。
  - コンソールのダウンロードはリージョンごとになる。コンソールへのサインインやIAMのイベントが記録される`us-east-1`も別途ダウンロードすること。

  コンソールのCloudTrail CSVではないCSVは、どのルールにもマッチしない行として読み込むのではなく、警告を出して読み込まない。フィールド数が合わない行（多くは引用符の崩れ）や`Event time`が無い行はスキップし、これらを含む行単位の問題は行番号とともにエラーログに記録する。 (#204) (@fukusuket)

- Google WorkspaceのAdmin SDK Reports APIログ用のDFIRタイムラインを作成する`gws-timeline`コマンドを追加した。各アクティビティの`events[]`をサブイベントごとに1レコードへ分割し、`parameters[]`をトップレベルのフィールドに展開する（`UPPER_CASE`のパラメータ名には小文字のエイリアスも付与する。例: `NEW_VALUE` → `new_value`）。`service: google_workspace`および`service: google_workspace.<app>`を宣言したルールにマッチする。`config/gws_profile.yaml`を同梱している。 (#194) (@ecapuano)

- `aws-ct-timeline`、`azure-timeline`、`gws-timeline`に`-s, --sort`オプションを追加した。画面・CSV・JSON・JSONLの結果を、ログファイルの走査順ではなく時刻順に出力する。イベント時刻を時点として比較するため、`-l`や`Z`/`+09:00`が混在するログでも正しく並ぶ。時刻を解釈できない行は末尾に置き、同時刻の行は内容で並べるので、同じ検出結果集合・出力設定なら、ファイルの走査順に関係なく検出行が同じ順序になる。端末出力全体やDuckDBファイルのバイト一致は保証しない。`temporal_ordered`の相関では、同時刻イベントの入力順が検出成否に影響する場合がある。結果は実行終了までメモリに保持する(1結果あたり約1.3KB、`--raw-output`併用時は約3KB)。CloudTrailの190万件の検知では、ピークメモリが2.4GB(`--raw-output`併用時は5.5GB)増え、約70秒の実行時間が1〜2秒延びた。DuckDBのソート処理は`-s`の影響を受けず、DuckDBだけを出力する場合は追加のコピーを保持しない。下記の相関タイムスタンプ修正はDuckDBにも適用される。 (#195) (@fukusuket)

**改善:**

- `aws-ct-timeline`のデフォルト出力プロファイル(`config/aws_profile.yaml`)の列順を、AzureとGoogle Workspaceのプロファイルに揃えた。`Timestamp, RuleTitle, Level`の後に、サービス・操作・結果・誰が・どこから(`EventSource, EventName, ErrorCode, UserName, UserType, SrcIP`)、その他の詳細と続き、`RuleAuthor, Tags, RuleID`で終わる。これまでは`RuleAuthor`が3列目にあり、ノートPCなど画面の狭い環境では`Level`・`UserName`・`SrcIP`が画面外に押し出されていた。CSV出力をヘッダー名ではなく列の位置で読み込んでいるツールは修正が必要になる。 (#196) (@fukusuket)

- `aws-ct-summary`の`-s, --include-sts-keys`でイベントを絞り込まないようにした。これまでは`-s`を指定しないと、一時的なSTSアクセスキー(`ASIA...`)を使ったイベントがサマリーから丸ごと除外されていた。そのため、AssumeRole・SSO・コンソールセッション・EC2/Lambdaのロールによる操作の大半が見えず、侵害されたロールによる操作も含まれていた。今後はこれらのイベントも常に集計し、`-s`は`UserAccessKeyIDs`(JSONでは`user_access_key_ids`)に`ASIA...`のキーを表示するかどうかだけを切り替える。`aws-ct-metrics`での同じフラグの挙動と揃えた。出力の列は変わらないが、`-s`なしの場合、以前のバージョンよりプリンシパル数や件数が増える。また`aws-ct-summary`と`aws-ct-metrics`の両方で、`-s`をヘルプの`Filtering`から`Output`の項目に移し、何を切り替えるオプションかがわかるヘルプ文にした。 (#202) (@fukusuket)

**バグ修正:**

- `-f`で指定したファイルをログとして読めなかった場合（対応していないCSV、読み取り権限のないJSON・gzファイル、読めないParquetファイル、対応していない拡張子など）、何も表示されずに空の結果になっていた。`aws-ct-summary`と`aws-ct-search`はエラーを無視し、`aws-ct-metrics`は何も表示せずに終了し、タイムライン系のコマンドはそのファイルをDuckDBの`suzaku_meta.scanned_files`にスキャン済みとして記録していた。いずれも理由を赤字で表示してエラーログにも記録し、失敗したファイルはスキャン済みに数えないようにした。`-d`では、読めずにスキップしたファイルの数をスキャンの後に表示するようにした（理由はエラーログに記録する）。また、`-d`/`-f`のヘルプに対応しているすべての入力形式を載せた（`jsonl`と`csv`が抜けていた）。 (#204) (@fukusuket)

- 同じ実行でも結果サマリーの表示が変わることがある問題を修正した。「Top alerts」表とルール作成者の表は件数だけで並べていたため、件数が同じ項目の並びや上位5件に入る顔ぶれが`HashMap`の順序で変わり、「Dates with most total detections」も件数が同じ日付から任意に選んでいた。件数が同じ場合はルール名・作成者名の順に並べ、日付は最も早い日を採用するようにした。 (#195) (@fukusuket)
- 相関ルールの結果の`Timestamp`列と、サマリーで計上される日付が、スキャンが最後に到達した構成イベントから取られていた問題を修正した。この順序はファイルの走査順に依存するため、同じログでも実行ごとに時刻や日別件数が変わり得た。また`Timestamp`のフィールドが`.eventTime`ではないAzureとGoogle Workspaceの出力プロファイルでは、全構成イベントの時刻が` ¦ `で連結されて表示されていた。どちらも、構成イベントのうち最も新しい時刻を代表時刻として使い、その時点から表示を生成するようにした(小数秒を保持し、`-l`指定時はオフセット付きのローカル時刻)。サマリーの日別集計は`-l`指定時もUTCの日付を使う。そのため相関ルールのタイムスタンプと日別件数が以前のバージョンと異なる場合がある。 (#195) (@fukusuket)
- 相関（correlation）ルールだけが発火した実行で、`Results saved: None`と表示され、書き込んだばかりの出力ファイルを自分で削除してしまう問題を修正した。`write_correlation_record`が`flush_all`に検知結果があることを伝える`has_written`フラグを設定していなかったことが原因である。 (#194) (@ecapuano)
- 出力プロファイルの`Timestamp`がネストしたパス（`.id.time`）の場合に、`--timeline-start`/`--timeline-end`と`--time-offset`がすべてのイベントを除外してしまう問題を修正した。時刻フィルタがフラットなフィールド名としてしか検索していなかったためである。ネストした指定も解決するようにし、フラットなキーの挙動は変更していない。 (#194) (@ecapuano)

**その他:**

- `Cargo.lock`を更新し、DuckDB 1.10506.1、ParquetおよびArrow JSON 59.3.2、Clap 4.6.7、Ureq 3.5.0、Serde JSON 1.0.154、Regex 1.13.1、Rayon 1.12.0と、それらの実行時・セキュリティ関連依存パッケージを含む、互換性のある最新の直接・間接依存クレートに更新した。DuckDB 1.20000のbundledバックエンドはLinux AArch64でリンクできないため除外している。更新後の依存関係で全ターゲットのテストスイートが成功することを確認した。 (@YamatoSecurity)
- CVE-2026-73295への対応としてMkDocs Materialを9.8.0へ更新した。 (#200) (@Shirofune-Security)
- GitHub Actionsを更新し、ドキュメント用ワークフローで使用するすべてのActionを完全なコミットSHAで固定した。 (#201) (@Shirofune-Security)
- ドキュメントサイトに`aws-ct-search`専用のコマンドリファレンスを追加した。 (#197) (@fukusuket)

## 2.0.1 [2026/08/24] - El Niño Release

**バグ修正:**

- `-G, --geo-ip` で一致したタイムラインイベントを GeoIP エンリッチメントしていても、`--raw-output` は `SrcASN`・`SrcCity`・`SrcCountry` を出力せず、GeoIP が無効であるかのように見えていた。生のターミナル出力、JSON、JSONL が同じプロファイル由来のエンリッチメント経路を使用するようにし、元のイベントフィールドと Sigma メタデータを保持したまま GeoIP フィールドを追加するようにした。 (#184) (@vitorparras)
- イベントのタイムスタンプ取得時に、出力プロファイルのフィールド指定をそのまま `Event::get` に渡していた問題を修正した。プロファイルの指定は先頭にドットが付き `|` 区切りのフォールバックリストにもなる（`.eventTime`、`.time|.eventTimestamp|.CreationTime`）一方、`Event::get` はドットなしのフィールド名を受け取るため、常に `None` が返っていた。この影響で、サマリーの `Dates with most total detections` が `n/a` となり、`first_event_time`/`last_event_time` が設定されず、さらに **Sigma の相関（correlation）ルールが一切発火しなかった**（同梱の相関ルール5本がすべて無効）。該当する3箇所すべてで、`Timestamp` カラムと同じ「存在する最初の候補を採用する」ルールの共通ヘルパー経由で解決するようにし、表示値と分析値が食い違わないようにした。 (#191) (@fukusuket)

**その他:**

- リリースに向けて`Cargo.lock`を更新した。宣言されているMSRV（`rust-version = "1.97.1"`）と互換性のある最新バージョンへ59パッケージを更新した。主なものは`arrow`/`parquet` 59.1 → 59.2、`clap` 4.6.5 → 4.6.6、`maxminddb` 0.30.0 → 0.30.3、`duckdb` 1.10504 → 1.10505、`libgit2-sys` 1.9.6 → 1.9.7、および`regex`・`serde_json`・`tempfile`・`rayon`・`icu_*`系である。`Cargo.toml`のバージョン指定は一切変更していないため、すべての更新は#189で設定した下限の範囲内に収まっている。なお`comfy-table` 8.0.0への更新は意図的に見送った。テーブルAPIが再設計されており（`modifiers`モジュールと`load_preset`が削除され、`TableStyle`の構造も変更）、Suzakuが描画するすべてのテーブルに手を入れるコード移行が必要になるため、パッチリリースに含めるべき変更ではないと判断した。 (@YamatoSecurity)

## 2.0.0 [2026/07/31] - Black Hat Arsenal USA 2026 Release

**新機能:**

- Azureログ用のDFIRタイムラインを作成する`azure-timeline`コマンドを追加した。 (#109) (@fukusuket)
- CloudTrailログを検索するための`aws-ct-search`コマンドを追加した。(#117) (@fukusuket)
- UUIDを指定してルールを読み込み対象から除外できる除外リストファイル（`config/aws_ignore_rule_list.txt`）に対応した。これにより、置き換えられた重複ルールをリポジトリに残したまま読み込まないようにできる。 (#136) (@YamatoSecurity)
- AWS系コマンド（`aws-ct-timeline`、`aws-ct-metrics`、`aws-ct-summary`、`aws-ct-search`）の `-f` と `-d` の両方で Parquet（`.parquet`）入力に対応した。各行を1つのJSONイベントに変換する。ネストされたstruct型カラムはネストされたオブジェクトになり、JSON文字列として格納されたCloudTrailの既知のエンベロープフィールド（`userIdentity`、`requestParameters`、`responseElements` など。Athena CTAS / Glue / Firehose パイプラインが生成する形式）はオブジェクトに復元してルールがネストされた値にマッチできるようにし、タイムゾーンなしの `eventTime` TIMESTAMPカラムはUTCとしてマークして時刻フィルタとサマリが機能するようにした。snappy、gzip、zstd、lz4圧縮に対応。 (@nishikawaakira)

**改善:**

- 10個の依存クレートのバージョン指定をワイルドカード（`"*"`）から明示的な下限付きに変更した。これにより、将来の破壊的変更を含むリリースが`cargo update`で自動的に取り込まれることがなくなり、意図的なバージョン更新が必要になる。うち6個は1.0未満のクレートであり、Cargoのセマンティックバージョニングではマイナーバージョンの更新がすべて破壊的変更として扱われる。これは#131で実際に発生した問題であり、ワイルドカード指定の`cidr-utils`が省略形のCIDR表記を受け付けないバックエンドに更新された結果、Suzaku側は何も変更していないにもかかわらず`--geo-ip`が起動時にパニックしていた。解決されるバージョンは変わらない（下限指定の有無にかかわらず`cargo update`は同一の`Cargo.lock`を生成する）。 (#189) (@YamatoSecurity)
- 実行を終了するエラーの表示色をすべて赤に統一し、`--no-color` にも対応させた。従来は色が統一されておらず、一部（存在しない入力パス、不正な `-m, --min-level`、ルールフォルダや出力プロファイルの未検出、`-C` なしでの出力ファイル上書き、`update-rules` の失敗）はターミナルの既定色で表示され、逆に一部は `--no-color` を無視する赤色のハードコードになっていた。これらを `fatal_error()` と共通の `error_msg()` ヘルパーに集約した。 (@fukusuket)
- ログ処理中に発生した警告・エラー（読み込めずスキップしたファイル、ディレクトリスキャンの失敗、相関イベント処理のエラー、悪用AWS APIリストの読み込み失敗など）を、ターミナルではなく `logs/errorlog-<YYYYMMDD_HHMMSS>.log` に出力するようにした。これによりプログレスバーの表示が崩れたり、結果サマリーがメッセージで埋もれたりしなくなる。ファイルは出力すべきメッセージがある場合のみ作成され、先頭行には実行したコマンドラインを出力する。実行の最後に `Warnings and errors: <件数> messages saved to <パス>` の1行のみを表示する。実行を中断する致命的なエラーは従来どおりターミナルにも表示する。 (@fukusuket)
- `aws-ct-summary` の `-t, --output-type` をタイムライン系コマンドと同様に形式**名**で指定する方式に変更し、**DuckDB** 出力を追加した。`csv`・`json`・`jsonl`・`duckdb` をカンマ区切り（または繰り返し）で指定できる（例: `-t csv,duckdb`）。CSV では各プリンシパルの API 呼び出しや属性が複数行のセルにまとめられており SQL で扱えないため、DuckDB 出力では**リレーショナル**な3テーブル構成にした。`summary`（プリンシパルごとに1行）、`summary_api_calls`（プリンシパルと API ごとに1行、`abused_success`/`abused_failed`/`other_success`/`other_failed` のラベル付き）、`summary_attributes`（プリンシパルと値ごとに1行、`aws_region`/`src_ip`/`access_key_id`/`user_agent` のラベル付き）である。これにより、悪用された API を呼び出したプリンシパルがどの送信元 IP を使っていたかといった、CSV では答えられない問いが通常の JOIN で解けるようになる。（破壊的変更: 数字 `-t 1..5` は他コマンドと同様に名前指定へ置き換えられた。） (@YamatoSecurity)
- `aws-ct-timeline`・`azure-timeline` の `-t, --output-type` を数字ではなく形式**名**を指定する方式に変更し、**DuckDB** 出力を追加した。`csv`・`json`・`jsonl`・`duckdb` をカンマ区切り（または繰り返し）で指定して、任意の組み合わせを同時に出力できる（例: `-t csv,duckdb`）。DuckDB 出力は、出力プロファイルの各項目を列に持つ `timeline` テーブルを含む自己完結型の `.duckdb` データベースファイルである。（破壊的変更: 数字 `-t 1..5` は名前指定に置き換えられた。`aws-ct-search` は同じオプションを共有するため同様に名前形式に対応する。） (@YamatoSecurity)
- `aws-ct-timeline` および `azure-timeline` の出力に `Tags` カラムを追加した。ルールの Sigma `tags` リストを（破棄せずに）Hayabusa のように ` ¦ ` 区切りの1つの文字列として出力する。ATT&CK のタクティクスは Hayabusa と共通の編集可能な `config/mitre_tactics.txt` テーブルを使って略記され（例: `attack.credential-access` は `CredAccess`）、テクニックやグループも短縮される（`attack.t1562.001` は `T1562.001`、`attack.g0035` は `G0035`）。タクティクスのハイフン表記とアンダースコア表記の両方に対応する。JSON 出力では値をフラットな文字列のまま保持する。 (#62) (@YamatoSecurity)
- `aws-ct-timeline` および `azure-timeline` コマンドに、イベントのタイムスタンプを（UTC ではなく）実行環境のローカルタイムゾーンで明示的な UTC オフセット付きで出力する `-l, --localtime` オプションを追加した（例: JST では `2023-07-10 12:27:45` が `2023-07-10 21:27:45+09:00` になる）。解析できないタイムスタンプは従来どおり UTC 表記にフォールバックする。 (#34) (@YamatoSecurity)
- `sigma-rust` をリリース版の `v0.7.1` に更新し、その他の依存クレートもすべて最新版に更新した。`sigma-rust` v0.7.1 は suzaku が利用している Sigma の相関（correlation）機能を維持したまま、YAML バックエンドを非推奨の `serde_yml`/`noyalib`（ルールやイベント中の64ビット符号なし整数の大きな値を精度の落ちた浮動小数点として解析していた）から、活発にメンテナンスされている `yaml_serde` に移行し、`u64` の正しい解析を回復した。 (@YamatoSecurity)
- `azure-timeline` が SigmaHQ の Microsoft 365 ルールを読み込み・マッチできるようにした。これらのルールは `logsource.service` を `audit`/`exchange`/`threat_detection`/`threat_management` として宣言しているが、従来は `m365` しか認識されず、アップストリームの m365 ルールがすべて読み込み時に破棄されていた。これらのサービスを `m365` と同じ Unified Audit Log の判別（`Workload`/`RecordType`）で振り分けるようにした。 (#137) (@YamatoSecurity)
- 異なるログソースの取り扱いを容易にするため、コードをリファクタリングした。 (@fukusuket)
- Microsoft Graph API JSON形式のAzureログに対応した。 (#113) (@fukusuket)
- `azure-timeline`が、Azure Monitorの診断設定BLOBやEvent Hubメッセージで使われる`{ "records": [...] }`形式のバッチエンベロープを展開するようにした（ファイル全体・行単位の両方に対応）。これにより、これらのエクスポートが単一のイベントではなくレコード単位で読み込まれるようになった。また、従来は読み込み時に破棄されていた`identity_protection`（`riskdetection`）および`privileged_identity_management`（`pim`）のルール種別も読み込み・マッチできるようにした。 (#130) (@YamatoSecurity)

- `azure-timeline`をMicrosoft 365統合監査ログ（Unified Audit Log）に対応させた。`AuditData`列・ラッパーを展開することで`Search-UnifiedAuditLog`のCSVエクスポート（およびJSON）を読み込み、UALのName/Value形式のプロパティバッグ（`ExtendedProperties`/`Parameters`など）をオブジェクトに変換してルールがネストされた値（例: `ExtendedProperties.UserAgent`）にマッチできるようにし、単一・整形済みのレコードオブジェクトも解析できるようにした。あわせて、時刻フィルタが未指定の場合にイベントが破棄されないよう修正し、`CreationTime`のタイムスタンプを解析できるようにし、ログソースのサービスとして`m365`を追加した。Azureの出力プロファイルも、従来のAzure Monitor専用の空欄になっていたカラムに代わり、DFIRで有用なM365のフィールド（`Workload`、`Operation`、`Result`、`User`、`SrcIP`、`TargetObject`、`UserAgent`、`AppId`、`LogonError`、および変更内容の`Parameters`/`ModifiedProperties`をまとめた`Details`）を出力するようにした。 (#129) (@YamatoSecurity)

- 既存の `--timeline-start/--timeline-end` オプション（ファイル内のイベントタイムスタンプに基づいて動作する）とは異なり、S3キーの日付プレフィックスに基づいてオブジェクトをフィルタリングする `--file-date-from/--file-date-to` オプションを追加した。 (#118) (@fukusuket)
- `aws-ct-summary`コマンドに、JSON形式で出力するための`-output-type`オプションを追加した。 (#123) (@fukusuket)
- `aws-ct-metrics`で複数フィールドを1回のスキャンでまとめて集計し、結果を拡充できるようにした。`-F, --field-name`はカンマ区切りのリストを受け付け（例: `-F sourceIPAddress,userAgent,userIdentity.arn,awsRegion,userIdentity.accessKeyId`）、フィールドごとにフルスキャンを繰り返すのではなく、1回のスキャンですべてのフィールドを集計する。各値について、その値の`FirstSeen`/`LastSeen`も出力するようにした。`-G, --geo-ip`を指定すると、IPアドレスとして解釈できる値に`SrcASN`/`SrcCity`/`SrcCountry`列が追加される。`-t, --output-type`でcsv/json/jsonl/duckdbを出力できる（DuckDB出力はそのままクエリできる単一の`metrics`テーブル）。`-s, --include-sts-keys`は`aws-ct-summary`と同様で、一時的な`ASIA...`のSTSキーは指定しない限り除外する。また、指定したフィールドを持たないイベントは破棄せず`-`として集計するようにしたため、割合はスキャンした全イベントに対する比率になる。さらに`-F`はスキャン開始前にCloudTrailのレコードフィールドと照合して検証するようにした。大文字小文字を誤った名前は、データセット全体をスキャンして全イベントを`-`として報告する代わりに、`'sourceIPaddress' is not a CloudTrail field. Did you mean 'sourceIPAddress'?`として即座に失敗する。APIごとに内容が異なるコンテナ（`requestParameters`・`responseElements`・`additionalEventData`など）配下の任意のパスは従来どおりそのまま指定できる。（破壊的変更: CSVの列が`EventName,Percent,Total`から`Field,Value,Count,Percent,FirstSeen,LastSeen`に変更された。） (@fukusuket)

**バグ修正:**

- `--geo-ip`がすべてのグローバルユニキャストIPv6アドレスを`Private`として報告し、データベースを参照していなかった問題を修正した。IPv6のグローバルユニキャスト空間全体である`2000::/3`がプライベート範囲として登録されていたため、日本のISPやAzureサインイン元などのパブリックアドレスが`SrcASN: Private` / `SrcCountry: -`と表示されていた。これは単に位置情報が欠けるだけでなく、事実と異なる情報を提示するものであり、分析者が`Private`を見て内部通信だと誤認する原因となる。IPv6もIPv4と同様に位置情報を付与するようにした。未指定・リンクローカル・ユニークローカル・マルチキャストアドレスは従来どおりプレースホルダーのままとなる。 (#182) (@YamatoSecurity)
- プロファイルの`SrcIP`フォールバックリストにおいて、先に並ぶフィールドが存在するものの利用できない値だった場合に`--geo-ip`の位置情報カラムが空になる問題を修正した。従来は*存在する*最初の候補を採用してから解析を試みていたため、`claims.ipaddr`が`""`、`"-"`、`host:port`形式（M365の`ClientIP`でよくある形式）などIPアドレスとして解析できない値を持っていると探索がそこで終了し、`callerIpAddress`にある有効なアドレスが参照されなかった。その結果、公開IPを含むレコードでも`SrcASN`/`SrcCity`/`SrcCountry`が`-`と表示されていた。IPアドレスとして解析できる最初の候補を採用するようにした。また`SrcIP`カラムも同じ選択ロジックを使うようにしたため、表示されるアドレスと位置情報を取得したアドレスが常に一致する。どの候補も解析できない場合は、`SrcIP`にはログに記録された値（AWSサービスによるイベントの`cloudtrail.amazonaws.com`など）がそのまま表示され、位置情報カラムは`-`となる。 (#183) (@YamatoSecurity)
- `aws-ct-metrics`のテーブルおよびCSVの1列目の見出しが、`-F`で別のフィールドを集計した場合でも常に`EventName`になっていた問題を修正した（`sourceIPAddress`を集計すると、IPアドレスの列に`EventName`という見出しが付いていた）。実際に集計したフィールド名を見出しに使用するようにした。また、`-o`で既存ファイルを無言で上書きしていたため、他のコマンドと同様に上書きには`-C, --clobber`を必要とするようにした。さらに、件数が同じ値は値でソートするようにしたため、`HashMap`の順序で行が入れ替わることがなくなり、同じ入力に対して常に同じ出力になる。 (@fukusuket)
- `Results Summary` の「Data reduction」行が、デバッグビルドでパニック（`attempt to subtract with overflow`）していた問題を修正した（リリースビルドでは約 1.8×10¹⁹ という無意味な件数、空入力では `NaN%` を表示していた）。相関（correlation）結果はベーススキャンで既に数えたイベントに対して `event_with_hits` を再度加算するため、`event_with_hits` が `total_events` を上回ることがあった。件数を飽和減算（saturating）で計算し、パーセンテージも空データセットに対してガードするようにした。 (#163) (@YamatoSecurity)
- `aws-ct-summary` が各エントリの時間範囲を誤って報告していた問題を修正した。集計対象のリージョン・送信元IP・アクセスキー・ユーザーエージェント・API それぞれの `first_seen`/`last_seen` が、キーを最初に挿入した時点のデータセット全体の最小/最大値で一度だけ設定され、その後更新されていなかったため、そのエントリ自身の初回/最終発生時刻ではなくデータセット全体の範囲を表示していた。各エントリが、実際にそのキーに該当したイベントの初回/最終時刻を追跡するようにした。 (#160) (@YamatoSecurity)
- 読み込めなかった入力ファイル（アクセス権限なし・UTF-8 として不正な内容・スキャン中に削除・破損した/サイズ超過の `.gz`）をスキャンがスキップする際に、無言で読み飛ばすのではなく警告（`[WARNING] Skipping <file>: <reason>`）を表示するようにした。従来はそのようなファイルも合計ファイル数には数えられつつ無言でスキップされ、報告されるカバレッジが過大になっていた。ディレクトリスキャンと単一ファイル入力の両方に適用され、gzip のサイズ上限警告もこの呼び出し側の1箇所に集約した。 (#161) (@YamatoSecurity)
- `aws-ct-search` が不正な `--regex` 値でパニックしていた問題を修正した（`.expect()` でコンパイルしていた）。不正なパターンは明確なエラーを表示してクリーンに終了するようにした。また、`FIELD:VALUE` のコロンを欠いた不正な `--filter` は、従来は無言で無視されていたが、起動時に拒否するようにした。さらに、`aws-ct-summary` が abused AWS API リストを開けなかった際の警告に、探索したパスと「全 API 呼び出しが非不正として分類される」旨を明記するようにした。 (#162) (@YamatoSecurity)
- `--geo-ip` によるエンリッチメント（`SrcASN`/`SrcCity`/`SrcCountry`）が `azure-timeline`/M365 ログでは無言で機能していなかった問題を修正した。送信元 IP を AWS CloudTrail にしか存在しない `sourceIPAddress` フィールドから固定で解決していたため、`SrcIP` を `callerIpAddress`/`ClientIP` などにマッピングする Azure/M365 プロファイルでは、ルーティング可能なパブリック IP を持つイベントでもこれらの列が常に `-` になっていた。送信元 IP を（他の列と同じ `|` 区切りのフォールバックで）プロファイルの `SrcIP` フィールド仕様から解決するようにし、Azure/M365 でも AWS と同様にエンリッチメントされるようにした。 (#159) (@YamatoSecurity)
- 不正な `--timeline-start` / `--timeline-end` / `--time-offset` の値を、イベントごとに解析して**全イベント**を無言で読み飛ばす（空のタイムライン・警告なし）のではなく、起動時に明確なエラーで拒否するようにした（例: RFC 3339 形式ではない `--timeline-start 2024-01-01`）。また、空のオフセット・末尾の空白・マルチバイトの末尾文字で `parse_offset` がパニックしていた問題（分割位置をトリム前の長さから求めていた）を修正した。 (#150) (@YamatoSecurity)
- スキャン終了時の「Rule Authors」サマリーで、27バイトを超え24バイト目がマルチバイト文字の途中に来る作者名を切り詰める際に発生していたパニック（`byte index 24 is not a char boundary`）を修正した。日本語などの非ASCII作者名（Sigma ルールパックで一般的）で起きていた。切り詰めをバイトではなく文字単位で行うようにし、完了済みの結果が破棄されないようにした。 (#148) (@YamatoSecurity)
- CSV/表計算ソフトの数式インジェクション（CWE-1236）をレポート出力で無害化した。CSV のセルは攻撃者が影響を与えられるクラウドログのフィールド（`userAgent`、プリンシパル ARN、エラー文字列など）に由来し、`=`・`+`・`-`・`@`・タブ・CR で始まる値は Excel/LibreOffice/Sheets で開いた際に数式として評価されてしまう。これらの値は全ての CSV 出力箇所でアポストロフィを前置（表計算ソフトはテキスト強制マーカーとして扱う）するようにした。JSON/JSONL と標準出力は変更しない。 (#146) (@YamatoSecurity)
- gzip の展開サイズを制限し、展開爆弾（decompression bomb）による OOM を防いだ。スキャン対象ツリー内の細工された・破損した `.gz` が数GB（DEFLATE は約1032:1）に展開し、スキャン全体が OOM で強制終了される可能性があった。`.gz` 入力は展開後 3 GiB を上限とし、上限を超えるファイルは実行を中断せず警告を表示してスキップするようにした。 (#147) (@YamatoSecurity)
- `--geo-ip` がタイムライン出力を破壊していた問題を修正した。レコードの `sourceIPAddress` が解析可能な IP アドレスでない場合（`cloudtrail.amazonaws.com` などの AWS サービスイベントでは一般的）、GeoIP ルックアップがその生の文字列を*すべて*の出力列に返し、`Timestamp`・`EventName`・`RuleTitle` などを上書きしていた。エンリッチメントを `SrcASN`・`SrcCity`・`SrcCountry` の3列のみに限定し、アドレスを解決できない場合は `-` を出力するようにした。 (#145) (@YamatoSecurity)
- スキャンをRustのパニックとバックトレースで中断させていた入力・ファイルシステム関連のエッジケースを堅牢化した。スキャン対象ツリー内のUTF-8として不正なファイル名（結果が出る前の初期ファイル数カウントを中断させていた）、読み取り不可のサブディレクトリやスキャン中に削除されたファイル、書き込み不可の `--output` パスは、パニックの代わりにクリーンで実行可能なエラーを表示するようになった。ウォークのエラーは報告され、出力エラーは `Cannot write to output file …` を表示して非ゼロで終了する。`aws-ct-timeline`・`azure-timeline`・`aws-ct-search`・`aws-ct-metrics`・`aws-ct-summary` に適用される。 また、UTF-8 として不正なファイル名は（実パスをスキャン処理全体で保持することで）カウントだけされてスキップされるのではなく実際に読み込まれるようになり、`aws-ct-summary` の JSON/JSONL 出力でも書き込み不可の `--output` パスをクリーンに報告するようにした。 (#149) (@YamatoSecurity)
- `aws-ct-timeline`・`aws-ct-metrics`・`aws-ct-search`・`aws-ct-summary` コマンドが JSONL 入力（1行に1つの CloudTrail イベント、または `{ "Records": [...] }` バッチ）を無言で読み飛ばしていた問題を修正した。パーサーはファイル全体を単一の JSON として読み込み、失敗するとイベントを1件も返していなかった。行単位の JSONL 解析にフォールバックするようにし、`.jsonl` 拡張子のファイルも認識・読み込みできるようにした。 (#139) (@YamatoSecurity)
- `-T, --no-frequency-timeline`オプションが機能していなかったため削除した。また、作者表示のロジックバグを修正した。 (#110) (@fukusuket)
- 結果がなくても出力ファイルは保存されていた。 (#114) (@fukusuket)
- `aws-ct-summary`は、破損または不完全なログファイルを処理する際にパニックを起こしていた。 (#119) (@fukusuket)

- `--geo-ip`が起動時に`invalid IP address syntax`でパニックを起こしていた。プライベートIP判定に使っていた省略形のCIDR文字列（`10/8`、`172.16/12`、`2000::/3`など）が`cidr`クレートで受け付けられなくなったことが原因である。`cidr-utils`への依存をやめ、IPv4は標準ライブラリの`Ipv4Addr::is_private()`で、IPv6は手動のプレフィックス判定でプライベート範囲を確認するようにした。あわせて、それまで使われていなかったGeoIPの国・都市キャッシュを利用するようにした。 (#132) (@fukusuket)

## 1.1.0 [2025/08/14] - Obon Release

**改善:**

- `-R, --raw-output` は、`-o` が指定されていない場合に、ターミナルに生のログを出力する。(#101) (@fukusuket)

## 1.0.1 [2025/08/07] - Black Hat Arsenal USA 2025 Release

**バグ修正:**

- 無効なファイルやディレクトリ入力に対するエラー処理の改善 (#99) (@fukusuket)

## 1.0.0 [2025/07/31] - Black Hat Arsenal USA 2025 Release

**新機能:**

- `aws-ct-timeline`コマンドで相関ルール(`event_count`、`value_count`、`temporal`、`temporal_order`)に対応した。(#97) (@fukusuket)

**改善:**

- レベル名は`aws-ct-timeline`で省略されるようになった。(#68) (@fukusuket)
- ルールが見つからない場合は、エラーメッセージを出力するようになった。 (#76) (@fukusuket)
- `aws-ct-timeline`コマンドに`--timeline-offset`、`--timeline-start`、`--timeline-end`オプションを追加した。 (#58) (@fukusuket)
- `aws-ct-timeline`コマンドは、マルチスレッドに対応した。 (#32, #93) (@hach1yon)

## 0.2.1 [2025/05/25] - AUSCERT/SINCON Release 2

- リリース名を修正し、readmeを更新した。 (@yamatosecurity)

## 0.2.0 [2025/05/22] - AUSCERT Release

**新機能:**

- `aws-ct-summary`: 一意のARNごとに、イベント総数、使用地域、ユーザータイプ、アクセスキー、ユーザーエージェントなどのサマリーを作成する。 (#53) (@fukusuket)

**改善:**

- `aws-ct-timeline`と`aws-ct-summary`コマンド結果の送信元IPアドレスにMaxmindのジオロケーション情報を追加した。(#16)(@fukusuket)
- `--aws-ct-timeline`コマンドに`-R, --raw-output`オプションを追加し、検出があった場合に元々のJSONデータを出力するようにした。 (#67) (@fukusuket)

**バグ修正s:**

- `aws-ct-metrics`コマンドのCSVヘッダーは正しくなかった。 (#72) (@fukusuket)

## 0.1.1 [2025/04/24] - AlphaOne Release

**バグ修正:**

- いくつかのSigmaフィールド情報が正しく出力されなかった。 (#61) (@fukusuket)

# 最初リリース

## 0.1.0 [2025/04/20] - AlphaOne Release

**新機能:**

- `aws-ct-metrics`: AWS CloudTrailイベントを集計する
- `aws-ct-timeline`: AWS CloudTrailログでSigmaルールを使って攻撃の痕跡を検出する
- `update-rules`: Sigmaルールの更新
