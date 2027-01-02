# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
#
# Luật giữ cho bản release có thu gọn mã (isMinifyEnabled = true), thêm ngày 02/01/2027.
# jni/envi_jni.c tra lớp và hàm theo TÊN, nên trình thu gọn không được đổi tên hay xóa chúng:
#   - FindClass("io/github/npst6/ev/TapAction") và hàm dựng (int, String);
#   - các hàm native Java_io_github_npst6_ev_EnViNativeBridge_*.
# UNVERIFIED_ON_HOST: đường release chưa từng chạy (chưa có khóa ký ổn định).

-keep class io.github.npst6.ev.TapAction {
    public <init>(int, java.lang.String);
}

-keep class io.github.npst6.ev.EnViNativeBridge {
    native <methods>;
}

-keepclasseswithmembernames,includedescriptorclasses class * {
    native <methods>;
}
