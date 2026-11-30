# 测试样例

## 当前策略

kn 的测试分两类：

| 类型 | 位置 | 依赖 |
|---|---|---|
| 纯逻辑单测 | `tests/reflect.rs` 前 4 个用例 | 无文件 |
| 真实 deck 解码 | `tests/reflect.rs::real_deck_objects_decode` | 一份 `.key` |
| CLI 端到端 | `tests/cli_*.rs`（后续） | 样例 deck + kn 二进制 |

真实 deck 通过环境变量指定，缺省用本机一份 21 页示例：

```bash
export KN_SAMPLE_DECK=/path/to/deck.key
cargo test --release
```

找不到样例时相关用例会打印「跳过」并返回，不算失败——保证在干净机器上也能跑通逻辑测试。

## 后续

- `make_fixture.sh`：用 `kn new` + `kn add-slide` 生成一份最小可控样例（含文本框、形状、表格、图表各一），供 CLI 测试断言。
- 提交样例前先确认不含私有内容；样例进仓库时放 `tests/fixtures/mini.key`。
