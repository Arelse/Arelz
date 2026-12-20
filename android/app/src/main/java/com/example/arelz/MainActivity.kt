package com.example.arelz

import android.app.Activity
import android.os.Bundle
import android.view.View
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.EditText
import android.widget.Spinner
import android.widget.Toast
import org.mozilla.geckoview.GeckoRuntime
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoView

/**
 * Native host only: GeckoView must be hosted by an Android Activity.
 * Engine names, validation and URL building come from Rust via RustBridge.
 */
class MainActivity : Activity() {
    private lateinit var geckoView: GeckoView
    private lateinit var session: GeckoSession
    private var canGoBack = false
    private var engineIndex = 0

    companion object {
        // One runtime per process; creating it again is wasteful.
        private var runtime: GeckoRuntime? = null
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        geckoView = findViewById(R.id.geckoview)
        val spinner = findViewById<Spinner>(R.id.engine)
        val query = findViewById<EditText>(R.id.query)
        val go = findViewById<Button>(R.id.go)

        val names = (0 until RustBridge.engineCount()).map { RustBridge.engineName(it) ?: "" }
        spinner.adapter = ArrayAdapter(
            this,
            android.R.layout.simple_spinner_dropdown_item,
            names,
        )
        spinner.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long) {
                engineIndex = position
                query.hint = if (RustBridge.needsImageUrl(position)) "Paste an image URL" else "Search"
            }

            override fun onNothingSelected(parent: AdapterView<*>?) {}
        }

        val rt = runtime ?: GeckoRuntime.create(applicationContext).also { runtime = it }
        session = GeckoSession()
        session.navigationDelegate = object : GeckoSession.NavigationDelegate {
            override fun onCanGoBack(session: GeckoSession, canGoBack: Boolean) {
                this@MainActivity.canGoBack = canGoBack
            }
        }
        session.open(rt)
        geckoView.setSession(session)
        session.loadUri("https://search.brave.com/")

        go.setOnClickListener {
            val url = RustBridge.buildUrl(engineIndex, query.text.toString())
            if (url == null) {
                Toast.makeText(this, "Enter a search, or a full image URL for Google Lens", Toast.LENGTH_SHORT).show()
                return@setOnClickListener
            }
            session.loadUri(url)
        }
    }

    @Deprecated("Kept for compatibility with older Android versions")
    override fun onBackPressed() {
        if (canGoBack) session.goBack() else super.onBackPressed()
    }
}
