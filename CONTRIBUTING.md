# Contributing

Superbash の通常開発での branch とリリースの運用を定める。

## Branch の役割

| Branch | 役割 |
| --- | --- |
| `develop` | 開発中の変更を含む最新の branch。通常開発の統合先 |
| `main` | 安定版の最新の branch。リリース済みの内容だけを持つ |
| `release/v<version>` | リリース用の branch。リリースの都度、version tag と同じ version で切る |

## 通常開発

- 作業用の branch は `develop` から分岐する。
- PR の宛先は `develop` にする。
- `main` へ直接 commit・push しない。`main` はリリースの時だけ更新する。

## リリース

1. `develop` からリリース用の branch `release/v<version>` を切る（例: `release/v0.7.0`）。
2. リリースに要る調整（版上げ等）は、この branch で行う。
3. リリース用の branch を `main` へ merge する。
4. merge した `main` の commit に version tag `v<version>` を付ける（例: `v0.7.0`）。branch の version と tag の version は必ず一致させる。
5. リリース用の branch を `develop` へ merge し、リリース時の調整を `develop` に戻す。

Tag は `v<version>`、branch は `release/v<version>` と名前を分ける。同じ名前の tag と branch を作らない（Git の ref が曖昧になる）。
