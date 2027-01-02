/* SPDX-License-Identifier: MIT OR Apache-2.0 */
/* Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com> */
/* Cầu nối JNI chuẩn giữa `EnViInputMethodService.kt` và `libadapter_mobile.so` (`envi_mobile.h`). */

#include <jni.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "../../../crates/adapter-mobile/include/envi_mobile.h"

static jclass g_tap_action_cls = NULL;
static jmethodID g_tap_action_ctor = NULL;

/* Tra lớp hoặc hàm dựng hỏng thì JVM để lại một ngoại lệ đang treo; gọi tiếp JNI khi còn treo là hành vi
 * không xác định (rà soát 02/01/2027: bản thu gọn mã đổi tên lớp TapAction là gặp ngay). Xóa nó đi rồi
 * trả NULL, phía Kotlin coi NULL là "để phím đi thẳng". */
static void clear_pending_exception(JNIEnv *env) {
    if ((*env)->ExceptionCheck(env)) {
        (*env)->ExceptionClear(env);
    }
}

/* Đổi UTF-8 chuẩn sang UTF-16. `out` phải chứa được `len` đơn vị: mỗi byte UTF-8 cho ra nhiều nhất một
 * đơn vị UTF-16 (chuỗi 4 byte cho ra 2). Byte sai chuẩn thành U+FFFD. Trả về số đơn vị đã ghi. */
static size_t utf8_to_utf16(const unsigned char *s, size_t len, jchar *out) {
    size_t i = 0;
    size_t n = 0;
    while (i < len) {
        unsigned char b = s[i];
        size_t extra = 0;
        uint32_t cp = b;
        int ok = 1;
        if (b >= 0xC2 && b <= 0xDF) {
            extra = 1;
            cp = b & 0x1Fu;
        } else if (b >= 0xE0 && b <= 0xEF) {
            extra = 2;
            cp = b & 0x0Fu;
        } else if (b >= 0xF0 && b <= 0xF4) {
            extra = 3;
            cp = b & 0x07u;
        } else if (b >= 0x80) {
            ok = 0;
        }
        if (ok && extra >= len - i) {
            ok = 0;
        }
        for (size_t k = 1; ok && k <= extra; k++) {
            unsigned char c = s[i + k];
            if ((c & 0xC0u) != 0x80u) {
                ok = 0;
            } else {
                cp = (cp << 6) | (c & 0x3Fu);
            }
        }
        if (!ok || cp > 0x10FFFFu || (cp >= 0xD800u && cp <= 0xDFFFu)) {
            out[n++] = (jchar)0xFFFD;
            i += 1;
            continue;
        }
        i += extra + 1;
        if (cp >= 0x10000u) {
            cp -= 0x10000u;
            out[n++] = (jchar)(0xD800u | (cp >> 10));
            out[n++] = (jchar)(0xDC00u | (cp & 0x3FFu));
        } else {
            out[n++] = (jchar)cp;
        }
    }
    return n;
}

/* `NewStringUTF` nhận "Modified UTF-8" của Java, không phải UTF-8 chuẩn: ký tự ngoài mặt phẳng cơ bản
 * (biểu tượng cảm xúc trong nội dung gõ tắt) ở dạng 4 byte là dữ liệu sai với nó. Lõi Rust trả UTF-8
 * chuẩn, nên tự đổi sang UTF-16 rồi dùng `NewString` (02/01/2027). */
static jstring new_jstring_from_utf8(JNIEnv *env, const char *utf8) {
    size_t len = strlen(utf8);
    jchar *units = (jchar *)malloc((len > 0 ? len : 1) * sizeof(jchar));
    if (units == NULL) {
        return NULL;
    }
    size_t n = utf8_to_utf16((const unsigned char *)utf8, len, units);
    jstring text = (*env)->NewString(env, units, (jsize)n);
    free(units);
    return text;
}

JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM *vm, void *reserved) {
    (void)reserved;
    JNIEnv *env = NULL;
    if ((*vm)->GetEnv(vm, (void **)&env, JNI_VERSION_1_6) != JNI_OK || env == NULL) {
        return JNI_ERR;
    }
    jclass local = (*env)->FindClass(env, "io/github/npst6/ev/TapAction");
    if (local != NULL) {
        g_tap_action_cls = (jclass)(*env)->NewGlobalRef(env, local);
        (*env)->DeleteLocalRef(env, local);
        if (g_tap_action_cls != NULL) {
            g_tap_action_ctor = (*env)->GetMethodID(env, g_tap_action_cls, "<init>", "(ILjava/lang/String;)V");
        }
    }
    clear_pending_exception(env);
    return JNI_VERSION_1_6;
}

JNIEXPORT void JNICALL JNI_OnUnload(JavaVM *vm, void *reserved) {
    (void)reserved;
    JNIEnv *env = NULL;
    if ((*vm)->GetEnv(vm, (void **)&env, JNI_VERSION_1_6) == JNI_OK && env != NULL) {
        if (g_tap_action_cls != NULL) {
            (*env)->DeleteGlobalRef(env, g_tap_action_cls);
            g_tap_action_cls = NULL;
            g_tap_action_ctor = NULL;
        }
    }
}

JNIEXPORT jlong JNICALL
Java_io_github_npst6_ev_EnViNativeBridge_nativeNew(
    JNIEnv *env,
    jobject thiz,
    jint platform,
    jint method,
    jint modern_tone
) {
    (void)env;
    (void)thiz;
    EnViMobileHandle *handle = envi_mobile_new(
        (uint8_t)platform,
        (uint8_t)method,
        (uint8_t)modern_tone
    );
    return (jlong)(uintptr_t)handle;
}

JNIEXPORT void JNICALL
Java_io_github_npst6_ev_EnViNativeBridge_nativeFree(
    JNIEnv *env,
    jobject thiz,
    jlong handle_ptr
) {
    (void)env;
    (void)thiz;
    if (handle_ptr != 0) {
        envi_mobile_free((EnViMobileHandle *)(uintptr_t)handle_ptr);
    }
}

JNIEXPORT jlong JNICALL
Java_io_github_npst6_ev_EnViNativeBridge_nativeFieldChanged(
    JNIEnv *env,
    jobject thiz,
    jlong handle_ptr,
    jboolean is_password
) {
    (void)env;
    (void)thiz;
    if (handle_ptr == 0) {
        return 0;
    }
    return (jlong)envi_mobile_field_changed(
        (EnViMobileHandle *)(uintptr_t)handle_ptr,
        is_password ? 1u : 0u
    );
}

JNIEXPORT jobject JNICALL
Java_io_github_npst6_ev_EnViNativeBridge_nativeOnTap(
    JNIEnv *env,
    jobject thiz,
    jlong handle_ptr,
    jint key_kind,
    jint unicode_scalar,
    jlong timestamp_ms
) {
    (void)thiz;
    jclass cls = g_tap_action_cls;
    jmethodID ctor = g_tap_action_ctor;
    if (cls == NULL || ctor == NULL) {
        cls = (*env)->FindClass(env, "io/github/npst6/ev/TapAction");
        if (cls == NULL) {
            clear_pending_exception(env);
            return NULL;
        }
        ctor = (*env)->GetMethodID(env, cls, "<init>", "(ILjava/lang/String;)V");
        if (ctor == NULL) {
            clear_pending_exception(env);
            return NULL;
        }
    }
    if (handle_ptr == 0) {
        return (*env)->NewObject(env, cls, ctor, (jint)ENVI_MOBILE_PASS_THROUGH, NULL);
    }

    EnViMobileResult res = envi_mobile_on_tap(
        (EnViMobileHandle *)(uintptr_t)handle_ptr,
        (uint8_t)key_kind,
        (uint32_t)unicode_scalar,
        (uint64_t)timestamp_ms
    );

    jstring jtext = NULL;
    if (res.text_utf8 != NULL) {
        jtext = new_jstring_from_utf8(env, res.text_utf8);
        envi_mobile_free_string(res.text_utf8);
    }
    return (*env)->NewObject(env, cls, ctor, (jint)res.kind, jtext);
}
