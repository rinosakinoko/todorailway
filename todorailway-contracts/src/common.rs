pub use sec_delta::SecDelta;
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
