use std::time::{SystemTime, UNIX_EPOCH};

use reqwest::header::{ACCEPT, ACCEPT_LANGUAGE, CONTENT_TYPE, ORIGIN, REFERER, USER_AGENT};
use serde::Serialize;
use serde_json::Value;

use crate::error::{TranslateError, TranslateResult};
use crate::model::{NormalizedTranslationRequest, TranslationResponse};
use crate::provider::TranslationProvider;

const NIUTRANS_URL: &str = "https://test.niutrans.com/NiuTransServer/testaligntrans";
const NIUTRANS_PASS_TOKEN: &str = "254bc6ad5905f7104234b656339352be";
const NIUTRANS_LANGUAGE_MAP: &[(&str, &str)] = &[
    ("adh", "adh"),
    ("sq", "sq"),
    ("any", "any"),
    ("agr", "agr"),
    ("knj", "knj"),
    ("ake", "ake"),
    ("ar", "ar"),
    ("am", "am"),
    ("amu", "amu"),
    ("acr", "acr"),
    ("acu", "acu"),
    ("az", "az"),
    ("cpb", "cpb"),
    ("ifb", "ifb"),
    ("ee", "ee"),
    ("aym", "aym"),
    ("ga", "ga"),
    ("et", "et"),
    ("amk", "amk"),
    ("ify", "ify"),
    ("ojb", "ojb"),
    ("or", "or"),
    ("bdu", "bdu"),
    ("om", "om"),
    ("os", "os"),
    ("ach", "ach"),
    ("bin", "bin"),
    ("efi", "efi"),
    ("ish", "ish"),
    ("tpi", "tpi"),
    ("bdh", "bdh"),
    ("bsn", "bsn"),
    ("bba", "bba"),
    ("bch", "bch"),
    ("bfa", "bfa"),
    ("ba", "ba"),
    ("eu", "eu"),
    ("be", "be"),
    ("mww", "mww"),
    ("ber", "ber"),
    ("bam", "bam"),
    ("bqj", "bqj"),
    ("bno", "bno"),
    ("ptu", "ptu"),
    ("bg", "bg"),
    ("gbo", "gbo"),
    ("map", "map"),
    ("bi", "bi"),
    ("bem", "bem"),
    ("is", "is"),
    ("poh", "poh"),
    ("bnp", "bnp"),
    ("pl", "pl"),
    ("bs", "bs"),
    ("fa", "fa"),
    ("pot", "pot"),
    ("bus", "bus"),
    ("cbl", "cbl"),
    ("br", "br"),
    ("bqp", "bqp"),
    ("gug", "gug"),
    ("bas", "bas"),
    ("btx", "btx"),
    ("ccp", "ccp"),
    ("cha", "cha"),
    ("che", "che"),
    ("cv", "cv"),
    ("cdf", "cdf"),
    ("tn", "tn"),
    ("ts", "ts"),
    ("mps", "mps"),
    ("tt", "tt"),
    ("da", "da"),
    ("tet", "tet"),
    ("de", "de"),
    ("tbz", "tbz"),
    ("dv", "dv"),
    ("dyu", "dyu"),
    ("tih", "tih"),
    ("dik", "dik"),
    ("duo", "duo"),
    ("ru", "ru"),
    ("djk", "djk"),
    ("enx", "enx"),
    ("gur", "gur"),
    ("cfm", "cfm"),
    ("fo", "fo"),
    ("fr", "fr"),
    ("fil", "fil"),
    ("fj", "fj"),
    ("fi", "fi"),
    ("fy", "fy"),
    ("quw", "quw"),
    ("kg", "kg"),
    ("km", "km"),
    ("krs", "krs"),
    ("ka", "jy"),
    ("gu", "gu"),
    ("gub", "gub"),
    ("gof", "gof"),
    ("cnh", "cnh"),
    ("kk", "ka"),
    ("kk-Cyrl", "kk"),
    ("ht", "ht"),
    ("hlb", "hlb"),
    ("ko", "ko"),
    ("ha", "ha"),
    ("nl", "nl"),
    ("cnr", "me"),
    ("hui", "hui"),
    ("gil", "gil"),
    ("quc", "quc"),
    ("ky", "ky"),
    ("gbi", "gbi"),
    ("gl", "gl"),
    ("ca", "ca"),
    ("cs", "cs"),
    ("kac", "kac"),
    ("cki", "cki"),
    ("kab", "kab"),
    ("xal", "xal"),
    ("cak", "cak"),
    ("keo", "keo"),
    ("kn", "kn"),
    ("qxr", "qxr"),
    ("kpg", "kpg"),
    ("cjp", "cjp"),
    ("pss", "pss"),
    ("kek", "kek"),
    ("cni", "cni"),
    ("cop", "cop"),
    ("kbh", "kbh"),
    ("co", "co"),
    ("otq", "otq"),
    ("crh", "crh"),
    ("kbo", "kbo"),
    ("hr", "hr"),
    ("ksd", "ksd"),
    ("ku", "ku"),
    ("ckb", "ckb"),
    ("kle", "kle"),
    ("quz", "quz"),
    ("la", "la"),
    ("lv", "lv"),
    ("lo", "lo"),
    ("lsi", "lsi"),
    ("lt", "lt"),
    ("ln", "ln"),
    ("ond", "ond"),
    ("rn", "rn"),
    ("ngl", "ngl"),
    ("lg", "lg"),
    ("dop", "dop"),
    ("lb", "lb"),
    ("rw", "rw"),
    ("ro", "ro"),
    ("rmn", "rmn"),
    ("rug", "rug"),
    ("mad", "mad"),
    ("gv", "gv"),
    ("mg", "mg"),
    ("mt", "mt"),
    ("mr", "mr"),
    ("mrw", "mrw"),
    ("ml", "ml"),
    ("ms", "ms"),
    ("mdy", "mdy"),
    ("mhr", "mhr"),
    ("mam", "mam"),
    ("mk", "mk"),
    ("mah", "mah"),
    ("mni", "mni"),
    ("mi", "mi"),
    ("mn-Mong", "mo"),
    ("mn", "mn"),
    ("bn", "bn"),
    ("my", "my"),
    ("meu", "meu"),
    ("mos", "mos"),
    ("muv", "muv"),
    ("ntm", "ntm"),
    ("nhg", "nhg"),
    ("azb", "azb"),
    ("quh", "quh"),
    ("af", "af"),
    ("xh", "xh"),
    ("zu", "zu"),
    ("ne", "ne"),
    ("fuv", "fuv"),
    ("nyy", "nyy"),
    ("lnd", "lnd"),
    ("nop", "nop"),
    ("no", "no"),
    ("pap", "pap"),
    ("pck", "pck"),
    ("pa", "pa"),
    ("ata", "ata"),
    ("pt", "pt"),
    ("ps", "ps"),
    ("cas", "cas"),
    ("ny", "ny"),
    ("tw", "tw"),
    ("chr", "chr"),
    ("chq", "chq"),
    ("ja", "ja"),
    ("sv", "sv"),
    ("spy", "spy"),
    ("sm", "sm"),
    ("sr", "sr"),
    ("crs", "crs"),
    ("st", "st"),
    ("ssx", "ssx"),
    ("sg", "sg"),
    ("si", "si"),
    ("mrj", "mrj"),
    ("huv", "huv"),
    ("eo", "eo"),
    ("jiv", "jiv"),
    ("jmc", "jmc"),
    ("sk", "sk"),
    ("sl", "sl"),
    ("sw", "sw"),
    ("swp", "swp"),
    ("gd", "gd"),
    ("ceb", "ceb"),
    ("so", "so"),
    ("tg", "tg"),
    ("ty", "ty"),
    ("te", "te"),
    ("ta", "ta"),
    ("th", "th"),
    ("tpm", "tpm"),
    ("to", "to"),
    ("ctd", "ctd"),
    ("teo", "teo"),
    ("tex", "tex"),
    ("tig", "tig"),
    ("lcm", "lcm"),
    ("tmh", "tmh"),
    ("iou", "iou"),
    ("tyv", "tyv"),
    ("tr", "tr"),
    ("tk", "tk"),
    ("wsk", "wsk"),
    ("wal", "wal"),
    ("wrs", "wrs"),
    ("wlx", "wlx"),
    ("war", "war"),
    ("prk", "prk"),
    ("cy", "cy"),
    ("ug", "uy"),
    ("ve", "ve"),
    ("vun", "vun"),
    ("wol", "wol"),
    ("udm", "udm"),
    ("ur", "ur"),
    ("uk", "uk"),
    ("ppk", "ppk"),
    ("usp", "usp"),
    ("uz", "uz"),
    ("es", "es"),
    ("mbb", "mbb"),
    ("gnw", "gnw"),
    ("kyu", "kyu"),
    ("lcp", "lcp"),
    ("ssd", "ssd"),
    ("shp", "shp"),
    ("he", "he"),
    ("shi", "shi"),
    ("el", "el"),
    ("hmo", "hmo"),
    ("sid", "sid"),
    ("hwc", "hwc"),
    ("haw", "haw"),
    ("sd", "sd"),
    ("hu", "hu"),
    ("sn", "sn"),
    ("syc", "syc"),
    ("jae", "jae"),
    ("jac", "jac"),
    ("hy", "hy"),
    ("ace", "ace"),
    ("ig", "ig"),
    ("ikk", "ikk"),
    ("byr", "byr"),
    ("izz", "izz"),
    ("it", "it"),
    ("yi", "yi"),
    ("hi", "hi"),
    ("su", "su"),
    ("id", "id"),
    ("jv", "jv"),
    ("en", "en"),
    ("zyb", "zyb"),
    ("yon", "yon"),
    ("yua", "yua"),
    ("yo", "yo"),
    ("pil", "pil"),
    ("yue", "yue"),
    ("vi", "vi"),
    ("ti", "ti"),
    ("dje", "dje"),
    ("dtp", "dtp"),
    ("ifa", "ifa"),
    ("zh-CN", "zh"),
    ("zh-TW", "cht"),
    ("dz", "dz"),
    ("czt", "czt"),
];

#[derive(Debug, Clone)]
pub struct NiuTransProvider {
    client: reqwest::Client,
}

impl Default for NiuTransProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl NiuTransProvider {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }
}

#[derive(Debug, Serialize)]
struct NiuTransRequest<'a> {
    from: &'a str,
    to: &'a str,
    src_text: &'a str,
    source: &'a str,
    #[serde(rename = "dictNo")]
    dict_no: &'a str,
    #[serde(rename = "memoryNo")]
    memory_no: &'a str,
    #[serde(rename = "isUseDict")]
    is_use_dict: &'a str,
    #[serde(rename = "isUseMemory")]
    is_use_memory: &'a str,
    #[serde(rename = "pass_token")]
    pass_token: &'a str,
    time: u128,
}

#[async_trait::async_trait]
impl TranslationProvider for NiuTransProvider {
    fn name(&self) -> &'static str {
        "niutrans"
    }

    fn language_map(&self) -> &'static [(&'static str, &'static str)] {
        NIUTRANS_LANGUAGE_MAP
    }

    async fn translate(
        &self,
        request: &NormalizedTranslationRequest,
    ) -> TranslateResult<TranslationResponse> {
        let from = self
            .map_source_language(request.source_lang.as_ref())?
            .unwrap_or_else(|| "auto".to_string());
        let to = self.map_target_language(&request.target_lang)?;

        let payload = NiuTransRequest {
            from: &from,
            to: &to,
            src_text: &request.text,
            source: "text",
            dict_no: "",
            memory_no: "",
            is_use_dict: "0",
            is_use_memory: "0",
            pass_token: NIUTRANS_PASS_TOKEN,
            time: current_timestamp_millis(),
        };

        let response = self
            .client
            .post(NIUTRANS_URL)
            .header(ACCEPT, "application/json, text/plain, */*")
            .header(ACCEPT_LANGUAGE, "zh-CN,zh;q=0.9,en;q=0.8,en-GB;q=0.7,en-US;q=0.6,zh-TW;q=0.5")
            .header(CONTENT_TYPE, "application/json")
            .header(ORIGIN, "https://niutrans.com")
            .header(REFERER, "https://niutrans.com/")
            .header(USER_AGENT, "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/146.0.0.0 Safari/537.36 Edg/146.0.0.0")
            .json(&payload)
            .send()
            .await?;

        let status = response.status();
        let body: Value = response.json().await?;
        if !status.is_success() {
            return Err(TranslateError::ProviderFailed {
                provider: self.name().to_string(),
                message: body.to_string(),
            });
        }

        let translated_text =
            extract_translation_text(&body).ok_or_else(|| TranslateError::ProviderFailed {
                provider: self.name().to_string(),
                message: format!("unexpected response: {body}"),
            })?;

        Ok(TranslationResponse {
            provider: self.name().to_string(),
            translated_text,
            detected_source_lang: request
                .source_lang
                .as_ref()
                .map(|language| language.as_str().to_string()),
            target_lang: request.target_lang.as_str().to_string(),
        })
    }
}

fn current_timestamp_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default()
}

fn extract_translation_text(value: &Value) -> Option<String> {
    const DIRECT_KEYS: &[&str] = &[
        "tgt_text",
        "tar_text",
        "target_text",
        "translation",
        "translatedText",
        "dst",
        "result",
    ];
    const NESTED_KEYS: &[&str] = &["data", "result", "translation", "trans_result"];

    if let Some(object) = value.as_object() {
        for key in DIRECT_KEYS {
            if let Some(text) = object.get(*key).and_then(Value::as_str) {
                return Some(text.to_string());
            }
        }

        for key in NESTED_KEYS {
            if let Some(nested) = object.get(*key) {
                if let Some(text) = extract_translation_text(nested) {
                    return Some(text);
                }
            }
        }
    }

    if let Some(array) = value.as_array() {
        let mut parts = Vec::new();
        for item in array {
            if let Some(text) = extract_translation_text(item) {
                parts.push(text);
            }
        }

        if !parts.is_empty() {
            return Some(parts.join("\n"));
        }
    }

    value.as_str().map(str::to_string)
}
