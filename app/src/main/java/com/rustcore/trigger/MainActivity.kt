package com.rustcore.trigger

import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AppCompatActivity

class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        val inputPath = findViewById<EditText>(R.id.input_path)
        val btnExecute = findViewById<Button>(R.id.btn_execute)
        val logConsole = findViewById<TextView>(R.id.log_console)

        btnExecute.setOnClickListener {
            val path = inputPath.text.toString()
            if (path.isNotEmpty()) {
                try {
                    val result = RustEngine.java_trigger_path(path)
                    logConsole.append("\n[LOG]: $result")
                } catch (e: Exception) {
                    logConsole.append("\n[ERROR]: ${e.message}")
                }
            } else {
                logConsole.append("\n[WARN]: Please enter a path first!")
            }
        }
    }
}
