# TranslateAllInOne

一个基于 Rust 的聚合翻译 API 服务，目标是把不同翻译站点的请求方式、语言码差异和响应格式收敛成统一的 HTTP 接口。

当前特性：
- 统一的翻译请求与响应模型
- Provider 模块化设计，便于继续增加新的翻译 API
- 内部语言码标准化，再映射到各个 provider 的本地语言码
- HTTP 聚合服务接口

## 本地运行

要求：
- Rust stable

启动：

```bash
cargo run
```

默认监听：

```text
http://0.0.0.0:3000
```

## HTTP 接口

### 健康检查

```bash
curl http://127.0.0.1:3000/health
```

示例响应：

```json
{
  "status": "ok"
}
```

### 查看当前 provider

```bash
curl http://127.0.0.1:3000/providers
```

这个接口会返回当前注册的 provider，以及每个 provider 支持的语言映射表。

### 单 provider 或自动选择翻译

```bash
curl 'http://127.0.0.1:3000/translate' \
  -H 'content-type: application/json' \
  --data-raw '{
    "text": "Maple",
    "source_lang": "en",
    "target_lang": "zh-CN",
    "provider": "niutrans"
  }'
```

如果不传 `provider`，服务会按注册顺序尝试第一个可用 provider。

示例响应：

```json
{
  "provider": "niutrans",
  "translated_text": "枫树",
  "detected_source_lang": "en",
  "target_lang": "zh-CN"
}
```

### 聚合调用全部 provider

```bash
curl 'http://127.0.0.1:3000/translate/all' \
  -H 'content-type: application/json' \
  --data-raw '{
    "text": "Maple",
    "source_lang": "en",
    "target_lang": "zh-CN"
  }'
```

示例响应：

```json
{
  "results": [
    {
      "provider": "mock",
      "response": {
        "provider": "mock",
        "translated_text": "[en -> zh] Maple",
        "detected_source_lang": "en",
        "target_lang": "zh-CN"
      },
      "error": null
    },
    {
      "provider": "niutrans",
      "response": {
        "provider": "niutrans",
        "translated_text": "枫树",
        "detected_source_lang": "en",
        "target_lang": "zh-CN"
      },
      "error": null
    }
  ]
}
```

## 增加新的翻译 API

新增 provider 的基本步骤：

1. 在 `src/provider/` 下新增一个模块，例如 `foo.rs`
2. 实现 `TranslationProvider`
3. 提供该 provider 的 `language_map()`
4. 在 [src/main.rs](e:/Project/TranslateAllInOne/src/main.rs) 注册 provider

最小示例：

```rust
use crate::error::TranslateResult;
use crate::model::{NormalizedTranslationRequest, TranslationResponse};
use crate::provider::TranslationProvider;

pub struct FooProvider;

#[async_trait::async_trait]
impl TranslationProvider for FooProvider {
    fn name(&self) -> &'static str {
        "foo"
    }

    fn language_map(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("en", "en"),
            ("zh-CN", "zh"),
        ]
    }

    async fn translate(
        &self,
        request: &NormalizedTranslationRequest,
    ) -> TranslateResult<TranslationResponse> {
        todo!()
    }
}
```

注册：

```rust
register_providers!(registry, MockProvider, NiuTransProvider::default(), FooProvider);
```

## 当前内置 provider

- `mock`
- `niutrans`
- `aezhushou`
