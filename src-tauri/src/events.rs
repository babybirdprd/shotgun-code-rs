// This file can be used if specific event payload structs are numerous or complex.
// For now, most simple payloads are in models.rs or defined directly in emit_all calls.
// If you had, for example:
// use serde::Serialize;
// #[derive(Serialize, Clone)]
// pub struct MyCustomEventPayload { pub data: String, pub value: i32 }
// Then you would use it in app_handle.emit_all("myCustomEvent", MyCustomEventPayload { ... })
