package com.example.arelz

/**
 * Thin wrapper around the Rust library libarelz_android.so.
 * All engine logic (names, URL building, validation) lives in Rust.
 */
object RustBridge {
    init {
        System.loadLibrary("arelz_android")
    }

    external fun engineCount(): Int
    external fun engineName(index: Int): String?
    external fun needsImageUrl(index: Int): Boolean

    /** Returns the search URL, or null if the input is invalid. */
    external fun buildUrl(index: Int, query: String): String?
}
