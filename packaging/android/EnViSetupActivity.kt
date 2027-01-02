// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
package io.github.npst6.ev

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

/**
 * 1-Tap Android Onboarding Activity for EnVi Keyboard (0 network permissions).
 *
 * Android OS security requires the user to confirm enabling a third-party IME once;
 * this activity guides the user in 2 taps directly into system settings & input picker,
 * and opens the official Releases page in the system browser when requested.
 */
class EnViSetupActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(48, 72, 48, 48)
        }

        val title = TextView(this).apply {
            text = "EnVi — Bàn phím Tiếng Việt (Rust)"
            textSize = 22f
        }
        val desc = TextView(this).apply {
            text = "Lõi gõ ngoại tuyến, không quảng cáo. Kích hoạt trong 2 chạm để dùng ngay trên toàn hệ thống:"
            setPadding(0, 16, 0, 32)
        }

        val btnEnable = Button(this).apply {
            text = "Bước 1: Bật bàn phím EnVi trong Cài đặt"
            setOnClickListener {
                startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
            }
        }
        val btnSelect = Button(this).apply {
            text = "Bước 2: Chọn EnVi làm bàn phím mặc định"
            setOnClickListener {
                val imm = getSystemService(INPUT_METHOD_SERVICE) as InputMethodManager
                imm.showInputMethodPicker()
            }
        }
        val btnUpdate = Button(this).apply {
            text = "Mở trang bản mới (GitHub Releases)"
            setOnClickListener {
                startActivity(
                    Intent(
                        Intent.ACTION_VIEW,
                        Uri.parse("https://github.com/npst6/EnVi/releases/latest")
                    )
                )
            }
        }

        root.addView(title)
        root.addView(desc)
        root.addView(btnEnable)
        root.addView(btnSelect)
        root.addView(btnUpdate)
        setContentView(root)
    }
}
