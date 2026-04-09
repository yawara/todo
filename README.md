# OpenSpec x oh-my-codex 実験リポジトリ

このリポジトリは、**OpenSpec の spec-driven workflow** と **oh-my-codex の agent-driven workflow** を意図的にちゃんぽんした実験場です。

題材として、最小構成の個人向け Todo アプリを置いています。

- フロントエンド: React + TypeScript + Vite
- バックエンド: Rust + `actix-web`
- 永続化: SQLite + `sqlx`
- 配信形態: Rust サーバーが API とビルド済みフロントエンドをまとめて配信

このリポジトリの主眼は、Todo アプリそのものよりも、

- OpenSpec による要求・仕様管理
- oh-my-codex による計画・実装・検証の補助
- その両方を同じリポジトリでどう共存させるか

を試すことにあります。

## 何が混ざっているのか

### OpenSpec 側

`openspec/` には、仕様を主語にした成果物を置いています。

- [`openspec/specs/todo-management/spec.md`](/Users/ywr/todo/openspec/specs/todo-management/spec.md): 現在のベース仕様
- [`openspec/changes/archive/2026-04-09-create-personal-todo-app/`](/Users/ywr/todo/openspec/changes/archive/2026-04-09-create-personal-todo-app): 提案、設計、タスクの履歴

ここでは「アプリが何を満たすべきか」を管理します。

### oh-my-codex 側

`.codex/` と `.omx/` には、エージェント実行のための運用物を置いています。

- [`AGENTS.md`](/Users/ywr/todo/AGENTS.md): このリポジトリ全体の運用契約
- [`.codex/`](/Users/ywr/todo/.codex): プロンプト、スキル、エージェント定義
- [`.omx/plans/`](/Users/ywr/todo/.omx/plans): PRD や test spec などの実行補助アーティファクト
- [`.omx/state/`](/Users/ywr/todo/.omx/state): 実行中状態

こちらは「どう進めるか」「何を検証したか」「エージェントに何を守らせるか」を担います。

### この実験の前提

このリポジトリでは、あえて単一の真実の源泉に寄せ切っていません。

- 仕様の基準線は `openspec/`
- 実行上の文脈と補助計画は `.omx/`
- エージェント行動規約は `AGENTS.md` と `.codex/`

という分担で運用します。

きれいに一元化するためのテンプレートではなく、**spec-driven と agent-driven の摩擦を観察するためのサンプル**です。

## アプリの中身

実装されているのは、単一ユーザー向けの Todo アプリです。

- 一覧表示
- 作成
- タイトル編集
- 完了/未完了の切り替え
- 削除
- `all` / `active` / `completed` フィルタ
- Rust サーバーからの静的配信

API は `/api/todos` 以下にまとまっており、フロントエンドはそれを叩くシンプルな構成です。

## ディレクトリ構成

```text
.
├── AGENTS.md
├── openspec/           # 仕様、変更提案、設計、アーカイブ
├── .codex/             # スキル、プロンプト、エージェント定義
├── .omx/               # 実行状態、計画、ログ
├── src/                # Rust アプリ本体
├── migrations/         # SQLite migration
├── frontend/           # React + TypeScript + Vite
└── tests/              # API/静的配信の統合テスト
```

## ローカル起動

### 前提

- Rust / Cargo
- Node.js / npm

### 1. フロントエンド依存を入れる

```bash
cd frontend
npm install
```

### 2. 開発モードで起動する

バックエンド:

```bash
SERVE_FRONTEND=0 cargo run
```

フロントエンド:

```bash
cd frontend
npm run dev
```

Vite 開発サーバーは `/api` を `http://127.0.0.1:8080` にプロキシします。

### 3. 本番に近い形で起動する

先にフロントエンドをビルドしてから Rust サーバーを起動します。

```bash
cd frontend
npm run build
cd ..
cargo run
```

デフォルトでは `http://127.0.0.1:8080` で起動します。

## 環境変数

- `APP_BIND_ADDRESS`: バインド先。既定値は `127.0.0.1:8080`
- `APP_DB_PATH`: SQLite ファイルパス。既定値は `todo.db`
- `APP_DATABASE_URL`: `APP_DB_PATH` の代わりに直接 DB URL を指定したい場合に使う
- `SERVE_FRONTEND`: `true` のときビルド済みフロントエンドを配信。既定値は `true`
- `FRONTEND_DIST_DIR`: 配信対象のフロントエンド成果物。既定値は `frontend/dist`

`SERVE_FRONTEND=true` の場合、`frontend/dist/index.html` が存在しないとサーバーは起動しません。

## テスト

```bash
cargo test
cd frontend && npm test
cd frontend && npm run build
```

Rust 側では API と静的配信の統合テストを持ち、フロントエンド側では Vitest を使っています。

## このリポジトリをどう見るべきか

このリポジトリは、

- OpenSpec だけで綺麗に回す例
- oh-my-codex だけで完全自動化する例

のどちらでもありません。

むしろ、

- 仕様はどこまで OpenSpec に置くべきか
- 実行時の計画や検証メモを `.omx/` に持つと何が起きるか
- AGENTS.md で強い運用契約を入れると、仕様管理とどう衝突または補完するか

を試すための実験用リポジトリです。

破綻しない最小例として Todo アプリを使っていますが、本当に見たいのはその上に乗っている運用レイヤーです。
