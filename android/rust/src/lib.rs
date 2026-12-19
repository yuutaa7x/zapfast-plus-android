uniffi::setup_scaffolding!();

#[uniffi::export]
pub fn health_check() -> String {
    "zapfast-android ready".to_owned()
}
