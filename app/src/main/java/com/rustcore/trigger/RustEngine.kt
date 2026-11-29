package com.rustcore.trigger

object RustEngine {
    init {
        System.loadLibrary("rust_engine") // Nama library hasil build rust
    }

    external fun java_trigger_path(path: String): String
}
