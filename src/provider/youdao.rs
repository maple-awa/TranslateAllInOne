use std::collections::BTreeMap;
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

use reqwest::header::{ACCEPT, ACCEPT_LANGUAGE, COOKIE, ORIGIN, REFERER, USER_AGENT};
use reqwest::multipart::Form;
use serde::Deserialize;

use crate::error::{TranslateError, TranslateResult};
use crate::language::Language;
use crate::model::{NormalizedTranslationRequest, TranslationResponse};
use crate::provider::TranslationProvider;

const YOUDAO_SSE_URL: &str = "https://dict-trans.youdao.com/webtranslate/sse";
const YOUDAO_DEFAULT_TOKEN: &str = "34c9e63490044c03bd5426e7a96f04cc";
const YOUDAO_DEFAULT_SECRET_KEY: &str = "BdCYRtHAJxO7yNm9RHwU2JiFISIk62Ts";
const YOUDAO_KEY_ID: &str = "translate-webfanyi-webmain";
const YOUDAO_KEYFROM: &str = "webfanyi.webmain";
const YOUDAO_PRODUCT: &str = "webfanyi";
const YOUDAO_CLIENT: &str = "webmain";
const YOUDAO_SOURCE: &str = "webmain";
const YOUDAO_MODEL_NAME: &str = "llmLite";
const YOUDAO_LANGUAGE_MAP: &[(&str, &str)] = &[
    ("ar", "ar"),
    ("ca", "ca"),
    ("de", "de"),
    ("en", "en"),
    ("eo", "eo"),
    ("es", "es"),
    ("fr", "fr"),
    ("hi", "hi"),
    ("hu", "hu"),
    ("id", "id"),
    ("it", "it"),
    ("ja", "ja"),
    ("kk", "kk"),
    ("km", "km"),
    ("ko", "ko"),
    ("ms", "ms"),
    ("my", "my"),
    ("ne", "ne"),
    ("nl", "nl"),
    ("pt", "pt"),
    ("ro", "ro"),
    ("ru", "ru"),
    ("sv", "sv"),
    ("th", "th"),
    ("vi", "vi"),
    ("zh-CN", "zh-CHS"),
    ("zh-TW", "zh-CHT"),
];

#[derive(Debug, Clone)]
pub struct YoudaoProvider {
    client: reqwest::Client,
    token: String,
    secret_key: String,
    cookie: Option<String>,
}

impl Default for YoudaoProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl YoudaoProvider {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            token: env::var("YOUDAO_TOKEN")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| YOUDAO_DEFAULT_TOKEN.to_string()),
            secret_key: env::var("YOUDAO_SECRET_KEY")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| YOUDAO_DEFAULT_SECRET_KEY.to_string()),
            cookie: env::var("YOUDAO_COOKIE")
                .ok()
                .filter(|value| !value.trim().is_empty()),
        }
    }

    fn build_form(
        &self,
        request: &NormalizedTranslationRequest,
    ) -> TranslateResult<(Form, Option<String>)> {
        let from = self
            .map_source_language(request.source_lang.as_ref())?
            .unwrap_or_else(|| "auto".to_string());
        let to = self.map_target_language(&request.target_lang)?;
        let mystic_time = current_timestamp_millis().to_string();
        let yduuid = generate_yduuid();

        let mut fields = BTreeMap::new();
        fields.insert("appVersion", "1".to_string());
        fields.insert("client", YOUDAO_CLIENT.to_string());
        fields.insert("from", from.clone());
        fields.insert("i", request.text.clone());
        fields.insert("imei", "1".to_string());
        fields.insert("keyId", YOUDAO_KEY_ID.to_string());
        fields.insert("keyfrom", YOUDAO_KEYFROM.to_string());
        fields.insert("keyid", YOUDAO_KEY_ID.to_string());
        fields.insert("mid", "1".to_string());
        fields.insert("model", "1".to_string());
        fields.insert("modelName", YOUDAO_MODEL_NAME.to_string());
        fields.insert("mysticTime", mystic_time);
        fields.insert("network", "wifi".to_string());
        fields.insert("product", YOUDAO_PRODUCT.to_string());
        fields.insert("screen", "1".to_string());
        fields.insert("signSecretKey", self.secret_key.clone());
        fields.insert("source", YOUDAO_SOURCE.to_string());
        fields.insert("to", to);
        fields.insert("token", self.token.clone());
        fields.insert("useTerm", "false".to_string());
        fields.insert("vendor", "web".to_string());
        fields.insert("yduuid", yduuid);

        let (sign, point_param) = generate_sign_and_point_param(&fields, &self.secret_key);
        fields.insert("sign", sign);
        fields.insert("pointParam", point_param);

        let detected_source = request
            .source_lang
            .as_ref()
            .map(|language| language.as_str().to_string());

        let form = fields
            .into_iter()
            .fold(Form::new(), |form, (name, value)| form.text(name, value));

        Ok((form, detected_source))
    }
}

#[async_trait::async_trait]
impl TranslationProvider for YoudaoProvider {
    fn name(&self) -> &'static str {
        "youdao"
    }

    fn language_map(&self) -> &'static [(&'static str, &'static str)] {
        YOUDAO_LANGUAGE_MAP
    }

    async fn translate(
        &self,
        request: &NormalizedTranslationRequest,
    ) -> TranslateResult<TranslationResponse> {
        let (form, fallback_detected_source) = self.build_form(request)?;

        let mut builder = self
            .client
            .post(YOUDAO_SSE_URL)
            .header(ACCEPT, "*/*")
            .header(
                ACCEPT_LANGUAGE,
                "zh-CN,zh;q=0.9,en;q=0.8,en-GB;q=0.7,en-US;q=0.6,zh-TW;q=0.5",
            )
            .header(ORIGIN, "https://fanyi.youdao.com")
            .header(REFERER, "https://fanyi.youdao.com/")
            .header(
                USER_AGENT,
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/146.0.0.0 Safari/537.36 Edg/146.0.0.0",
            )
            .multipart(form);

        if let Some(cookie) = &self.cookie {
            builder = builder.header(COOKIE, cookie);
        }

        let response = builder.send().await?;
        let status = response.status();
        let body = String::from_utf8_lossy(&response.bytes().await?).into_owned();

        if !status.is_success() {
            return Err(TranslateError::ProviderFailed {
                provider: self.name().to_string(),
                message: body,
            });
        }

        let parsed = parse_sse_response(&body).ok_or_else(|| TranslateError::ProviderFailed {
            provider: self.name().to_string(),
            message: format!("unexpected sse response: {body}"),
        })?;

        if parsed.translated_text.is_empty() {
            return Err(TranslateError::ProviderFailed {
                provider: self.name().to_string(),
                message: format!("empty translated text in sse response: {body}"),
            });
        }

        Ok(TranslationResponse {
            provider: self.name().to_string(),
            translated_text: parsed.translated_text,
            detected_source_lang: parsed.detected_source_lang.or(fallback_detected_source),
            target_lang: request.target_lang.as_str().to_string(),
        })
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ParsedSseResponse {
    translated_text: String,
    detected_source_lang: Option<String>,
}

#[derive(Debug, Deserialize)]
struct YoudaoSseData {
    #[serde(rename = "transIncre")]
    trans_incre: Option<String>,
    #[serde(rename = "requestId")]
    request_id: Option<String>,
    #[serde(rename = "type")]
    translation_type: Option<String>,
}

fn generate_sign_and_point_param(
    fields: &BTreeMap<&'static str, String>,
    secret_key: &str,
) -> (String, String) {
    let mut entries: Vec<(&str, String)> = fields
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| (*key, value.clone()))
        .collect();
    entries.push(("key", secret_key.to_string()));

    let sign_payload = entries
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("&");
    let sign = format!("{:x}", md5::compute(sign_payload));
    let point_param = entries
        .iter()
        .map(|(key, _)| (*key).to_string())
        .collect::<Vec<_>>()
        .join(",");

    (sign, point_param)
}

fn parse_sse_response(raw: &str) -> Option<ParsedSseResponse> {
    let mut result = ParsedSseResponse::default();

    for block in raw.split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }

        let mut event_name = None;
        let mut data_lines = Vec::new();
        for line in block.lines() {
            if let Some(value) = line.strip_prefix("event:") {
                event_name = Some(value.trim());
            } else if let Some(value) = line.strip_prefix("data:") {
                data_lines.push(value.trim());
            }
        }

        let Some(event_name) = event_name else {
            continue;
        };
        if data_lines.is_empty() {
            continue;
        }

        let data = data_lines.join("\n");
        let Ok(payload) = serde_json::from_str::<YoudaoSseData>(&data) else {
            continue;
        };

        match event_name {
            "message" => {
                if let Some(chunk) = payload.trans_incre {
                    result.translated_text.push_str(&chunk);
                }
            }
            "begin" | "end" => {
                if let Some(translation_type) = payload.translation_type
                    && result.detected_source_lang.is_none()
                {
                    result.detected_source_lang =
                        parse_detected_source_lang_from_type(&translation_type);
                }
                let _ = payload.request_id;
            }
            _ => {}
        }
    }

    Some(result)
}

fn parse_detected_source_lang_from_type(value: &str) -> Option<String> {
    let (source, _) = value.split_once('2')?;
    normalize_youdao_language(source)
}

fn normalize_youdao_language(value: &str) -> Option<String> {
    match value {
        "zh-CHS" => Some("zh-CN".to_string()),
        "auto" => None,
        other => Language::parse(other)
            .map(|language| language.as_str().to_string())
            .ok()
            .or_else(|| Some(other.to_string())),
    }
}

fn current_timestamp_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default()
}

fn generate_yduuid() -> String {
    let seed = format!("{}-{}", current_timestamp_millis(), std::process::id());
    format!("{:x}", md5::compute(seed))
}

#[cfg(test)]
mod tests {
    use super::{generate_sign_and_point_param, parse_sse_response};
    use std::collections::BTreeMap;

    #[test]
    fn should_generate_sign_from_sample_payload() {
        let mut fields = BTreeMap::new();
        fields.insert("appVersion", "1".to_string());
        fields.insert("client", "webmain".to_string());
        fields.insert("from", "en".to_string());
        fields.insert("i", "Maple".to_string());
        fields.insert("imei", "1".to_string());
        fields.insert("keyId", "translate-webfanyi-webmain".to_string());
        fields.insert("keyfrom", "webfanyi.webmain".to_string());
        fields.insert("keyid", "translate-webfanyi-webmain".to_string());
        fields.insert("mid", "1".to_string());
        fields.insert("model", "1".to_string());
        fields.insert("modelName", "llmLite".to_string());
        fields.insert("mysticTime", "1775903057498".to_string());
        fields.insert("network", "wifi".to_string());
        fields.insert("product", "webfanyi".to_string());
        fields.insert("screen", "1".to_string());
        fields.insert(
            "signSecretKey",
            "BdCYRtHAJxO7yNm9RHwU2JiFISIk62Ts".to_string(),
        );
        fields.insert("source", "webmain".to_string());
        fields.insert("to", "zh-CHS".to_string());
        fields.insert("token", "34c9e63490044c03bd5426e7a96f04cc".to_string());
        fields.insert("useTerm", "false".to_string());
        fields.insert("vendor", "web".to_string());
        fields.insert("yduuid", "178f5ec350249a84f9a07d2035385312".to_string());

        let (sign, point_param) =
            generate_sign_and_point_param(&fields, "BdCYRtHAJxO7yNm9RHwU2JiFISIk62Ts");

        assert_eq!(sign, "24c6f2aca1d699a79162a5b04cf4a53d");
        assert_eq!(
            point_param,
            "appVersion,client,from,i,imei,keyId,keyfrom,keyid,mid,model,modelName,mysticTime,network,product,screen,signSecretKey,source,to,token,useTerm,vendor,yduuid,key"
        );
    }

    #[test]
    fn should_parse_youdao_sse_chunks() {
        let raw = "id:cfeb46d1-649f-4200-8907-2178e9ee97ff\n\
event:begin\n\
data:{\"requestId\":\"cfeb46d1-649f-4200-8907-2178e9ee97ff\",\"type\":\"en2zh-CHS\"}\n\
retry:3000\n\n\
id:cfeb46d1-649f-4200-8907-2178e9ee97ff\n\
event:message\n\
data:{\"transIncre\":\"枫\"}\n\
retry:3000\n\n\
id:cfeb46d1-649f-4200-8907-2178e9ee97ff\n\
event:message\n\
data:{\"transIncre\":\"树\"}\n\
retry:3000\n\n\
id:cfeb46d1-649f-4200-8907-2178e9ee97ff\n\
event:end\n\
data:{\"requestId\":\"cfeb46d1-649f-4200-8907-2178e9ee97ff\",\"type\":\"en2zh-CHS\"}\n\
retry:3000\n";

        let parsed = parse_sse_response(raw).expect("sse response should parse");

        assert_eq!(parsed.translated_text, "枫树");
        assert_eq!(parsed.detected_source_lang.as_deref(), Some("en"));
    }
}
