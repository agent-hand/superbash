//! 親の fixture（`reg195_support`）の自己確認。基点（9c3ed66）の製品で Green である事だけを確かめる。
//! #195 の仕様（3.2・3.3・6.4）の assert は持たない（それは `registration_form_relay_195.rs` と
//! `registration_existing_record_195.rs`）。ここが Red なら fixture の誤りで、製品の未実装では無い。

mod common;
mod reg195_support;

use std::time::Duration;

use reg195_support::*;
use serde_json::{Value, json};

/// record を置く → 通常の実行の葉の stdin に現行の形で届く → `completed` で同じ file が置き換わる。
#[tokio::test]
async fn fixture_seed_run_and_completed_use_the_same_record_file() {
    let st = boot("fx195-smoke").await;
    let c = st.connect(PROJECT).await;

    st.seed_record(PROJECT, &json!({ "token": "SYNTH-TOKEN-FX-1" }));
    let r = run_normal(&c).await;
    assert!(
        !common::is_error(&r),
        "run_normal が誤り: {}",
        result_json(&r)
    );
    let runs = st.launches(SUB_RUN);
    assert_eq!(runs.len(), 1, "通常の実行の葉の起動が 1 回で無い: {runs:?}");
    let stdin: Value = serde_json::from_str(runs[0]["stdin"].as_str().unwrap().trim())
        .unwrap_or_else(|e| {
            panic!(
                "通常の実行の stdin が JSON で無い: {e}: {}",
                runs[0]["stdin"]
            )
        });
    assert_eq!(
        stdin,
        json!({ "credentialRef": CREDENTIAL_REF, "credentials": { "token": "SYNTH-TOKEN-FX-1" } }),
        "seed した record が通常の実行の stdin に届いていない（record_path が製品の置き場と違う）"
    );

    st.set_plan(&json!({
        "begin": { "kind": "completed", "target": "t1", "credentials": { "token": "SYNTH-TOKEN-FX-2" } }
    }));
    let r = begin(&c, "t1").await;
    assert!(!common::is_error(&r), "begin が誤り: {}", result_json(&r));
    assert_eq!(
        st.launches(SUB_REG).len(),
        1,
        "登録コマンドの起動が 1 回で無い"
    );
    common::wait_until("record の置換", Duration::from_secs(10), || {
        st.record_bytes(PROJECT)
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            == Some(json!({ "token": "SYNTH-TOKEN-FX-2" }))
    })
    .await;
    assert_eq!(st.record_mode(PROJECT), Some(0o600));
    assert_eq!(
        st.record_dir_entries(PROJECT).len(),
        1,
        "{:?}",
        st.record_dir_entries(PROJECT)
    );

    let _ = c.cancel().await;
    st.server.stop().await;
}
