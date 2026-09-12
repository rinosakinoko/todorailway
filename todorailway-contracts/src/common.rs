pub use sec_delta::SecDelta;
pub use utc::SerializableUtc;
mod sec_delta {
    use chrono::TimeDelta;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::ops::{Deref, DerefMut};
    use ts_rs::TS;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TS)]
    #[ts(export, export_to = "../../src/bindings/contracts.ts")]
    #[ts(type = "number")] // i64よりもtsのnumberの方が扱える数が小さい。つまりユーザー入力がシステムの限界を超えることはないので、ts側ではnumberで十分。
    pub struct SecDelta(TimeDelta);

    // 1. シリアライズを「秒のi64」にする
    impl Serialize for SecDelta {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            serializer.serialize_i64(self.0.num_seconds())
        }
    }

    // 2. デシリアライズを「秒のi64」から復元する
    impl<'de> Deserialize<'de> for SecDelta {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let seconds = i64::deserialize(deserializer)?;
            TimeDelta::try_seconds(seconds)
                .map(SecDelta)
                .ok_or_else(|| serde::de::Error::custom("SecDelta overflow"))
        }
    }

    // 3. Derefを実装することで、元の TimeDelta のメソッドをそのまま呼び出せるようにする
    impl Deref for SecDelta {
        type Target = TimeDelta;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    impl DerefMut for SecDelta {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    // 4. Fromを実装することで、TimeDeltaからSecDeltaへの変換を簡単にする
    // 逆操作は、SecDeltaからTimeDeltaへの変換はDerefで可能。Copyなので。
    impl From<TimeDelta> for SecDelta {
        fn from(td: TimeDelta) -> Self {
            SecDelta(td)
        }
    }
}

mod utc {

    use std::ops::{Deref, DerefMut};

    use chrono::{DateTime, SecondsFormat, Utc};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use ts_rs::TS;
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TS)]
    #[ts(export, export_to = "../../src/bindings/contracts.ts")]
    #[ts(rename = "UtcString")]
    #[ts(type = "`${string}-${string}-${string}T${string}:${string}:${string}.${string}Z`")]
    pub struct SerializableUtc(DateTime<Utc>);

    // 1. utc の iso 文字列に変換する
    impl Serialize for SerializableUtc {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            // 常にミリ秒精度（.000）かつ末尾「Z」のISO文字列を生成
            let iso_str = self.0.to_rfc3339_opts(SecondsFormat::Millis, true);
            serializer.serialize_str(&iso_str)
        }
    }

    // 2. デシリアライズを「秒のi64」から復元する
    impl<'de> Deserialize<'de> for SerializableUtc {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let s = String::deserialize(deserializer)?;
            // ISO 8601 / RFC 3339 文字列を DateTime<Utc> にパースします
            let datetime = DateTime::parse_from_rfc3339(&s)
                .map_err(|e| serde::de::Error::custom(format!("Failed to parse DateTime: {}", e)))?
                .with_timezone(&Utc);

            Ok(SerializableUtc(datetime))
        }
    }
    // 3. Derefを実装することで、元の TimeDelta のメソッドをそのまま呼び出せるようにする
    impl Deref for SerializableUtc {
        type Target = DateTime<Utc>;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    impl DerefMut for SerializableUtc {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    // 4. Fromを実装することで、TimeDeltaからSecDeltaへの変換を簡単にする
    // 逆操作は、SecDeltaからTimeDeltaへの変換はDerefで可能。Copyなので。
    impl From<DateTime<Utc>> for SerializableUtc {
        fn from(dt: DateTime<Utc>) -> Self {
            SerializableUtc(dt)
        }
    }
}
