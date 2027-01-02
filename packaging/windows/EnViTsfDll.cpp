// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

// THỬ NGHIỆM, CHƯA PHÁT HÀNH (ghi rõ ngày 02/01/2027 sau đợt rà soát):
// - Tệp này KHÔNG nằm trong bộ cài: EnVi.iss không đóng gói DLL nào, không có bước regsvr32 hay
//   ITfInputProcessorProfiles::Register, nên Windows không biết tới text service này.
// - CI chỉ biên dịch thử (cl /c) để tệp không mục nát; chưa từng liên kết thành DLL và chạy.
// - Đường gõ đang phát hành là EnVi.exe: bắt phím bằng WH_KEYBOARD_LL, gửi chữ bằng SendInput.
// - UNVERIFIED_ON_HOST: chưa chạy trên máy Windows thật. Giữ lại làm điểm xuất phát nếu sau này làm TSF.
//
// EnViTsfDll.cpp — Windows TSF ITfTextInputProcessorEx + ITfKeyEventSink COM host for `adapter-win`.
// Compile on Windows with MSVC (Win32 SDK 10.0.19041+) linking `adapter_win.dll.lib`, `ole32.lib`, `uuid.lib`.
#include <windows.h>
#include <msctf.h>
#include <atomic>
#include <cstring>
#include <string>
#include "../../crates/adapter-win/include/envi_win.h"

namespace {
std::atomic<ULONG> g_dll_refs{0};

// {6A5E9E40-4F2B-4B9E-8C2E-7C5F4E1E9A01}
static const CLSID CLSID_EnViTextService = {
    0x6a5e9e40, 0x4f2b, 0x4b9e, {0x8c, 0x2e, 0x7c, 0x5f, 0x4e, 0x1e, 0x9a, 0x01}};

std::wstring utf8_to_wide(const char* utf8) {
    if (!utf8 || !*utf8) return {};
    int needed = MultiByteToWideChar(CP_UTF8, 0, utf8, -1, nullptr, 0);
    if (needed <= 1) return {};
    std::wstring out(static_cast<size_t>(needed - 1), L'\0');
    MultiByteToWideChar(CP_UTF8, 0, utf8, -1, &out[0], needed);
    return out;
}

class CEvEditSession final : public ITfEditSession {
public:
    CEvEditSession(ITfContext* ctx, std::wstring text)
        : ref_count_(1), ctx_(ctx), text_(std::move(text)) {
        if (ctx_) ctx_->AddRef();
    }
    ~CEvEditSession() {
        if (ctx_) ctx_->Release();
    }
    STDMETHODIMP QueryInterface(REFIID riid, void** ppv) override {
        if (!ppv) return E_INVALIDARG;
        *ppv = nullptr;
        if (IsEqualIID(riid, IID_IUnknown) || IsEqualIID(riid, IID_ITfEditSession)) {
            *ppv = static_cast<ITfEditSession*>(this);
            AddRef();
            return S_OK;
        }
        return E_NOINTERFACE;
    }
    STDMETHODIMP_(ULONG) AddRef() override { return ++ref_count_; }
    STDMETHODIMP_(ULONG) Release() override {
        ULONG c = --ref_count_;
        if (c == 0) delete this;
        return c;
    }
    STDMETHODIMP DoEditSession(TfEditCookie ec) override {
        if (!ctx_ || text_.empty()) return S_OK;
        ITfInsertAtSelection* ins = nullptr;
        if (SUCCEEDED(ctx_->QueryInterface(IID_ITfInsertAtSelection, reinterpret_cast<void**>(&ins))) && ins) {
            ITfRange* range = nullptr;
            ins->InsertTextAtSelection(ec, 0, text_.c_str(), static_cast<LONG>(text_.size()), &range);
            if (range) range->Release();
            ins->Release();
        }
        return S_OK;
    }

private:
    std::atomic<ULONG> ref_count_;
    ITfContext* ctx_;
    std::wstring text_;
};
}  // namespace

class CEvTextService final : public ITfTextInputProcessorEx, public ITfKeyEventSink {
public:
    CEvTextService() : ref_count_(1), client_id_(TF_CLIENTID_NULL), thread_mgr_(nullptr), handle_(envi_win_new(0, 1)) {
        ++g_dll_refs;
    }

    ~CEvTextService() {
        if (thread_mgr_ != nullptr) {
            thread_mgr_->Release();
            thread_mgr_ = nullptr;
        }
        if (handle_ != nullptr) {
            envi_win_free(handle_);
            handle_ = nullptr;
        }
        --g_dll_refs;
    }

    // IUnknown
    STDMETHODIMP QueryInterface(REFIID riid, void** ppv) override {
        if (!ppv) return E_INVALIDARG;
        *ppv = nullptr;
        if (IsEqualIID(riid, IID_IUnknown) || IsEqualIID(riid, IID_ITfTextInputProcessor) ||
            IsEqualIID(riid, IID_ITfTextInputProcessorEx)) {
            *ppv = static_cast<ITfTextInputProcessorEx*>(this);
        } else if (IsEqualIID(riid, IID_ITfKeyEventSink)) {
            *ppv = static_cast<ITfKeyEventSink*>(this);
        } else {
            return E_NOINTERFACE;
        }
        AddRef();
        return S_OK;
    }

    STDMETHODIMP_(ULONG) AddRef() override { return ++ref_count_; }
    STDMETHODIMP_(ULONG) Release() override {
        ULONG c = --ref_count_;
        if (c == 0) delete this;
        return c;
    }

    // ITfTextInputProcessor / Ex
    STDMETHODIMP Activate(ITfThreadMgr* mgr, TfClientId tid) override {
        return ActivateEx(mgr, tid, 0);
    }

    STDMETHODIMP ActivateEx(ITfThreadMgr* mgr, TfClientId tid, DWORD) override {
        client_id_ = tid;
        if (thread_mgr_ != nullptr) {
            thread_mgr_->Release();
            thread_mgr_ = nullptr;
        }
        if (mgr) {
            thread_mgr_ = mgr;
            thread_mgr_->AddRef();
            ITfKeystrokeMgr* ks = nullptr;
            if (SUCCEEDED(mgr->QueryInterface(IID_ITfKeystrokeMgr, reinterpret_cast<void**>(&ks))) && ks) {
                ks->AdviseKeyEventSink(client_id_, this, TRUE);
                ks->Release();
            }
        }
        return S_OK;
    }

    STDMETHODIMP Deactivate() override {
        if (thread_mgr_ != nullptr && client_id_ != TF_CLIENTID_NULL) {
            ITfKeystrokeMgr* ks = nullptr;
            if (SUCCEEDED(thread_mgr_->QueryInterface(IID_ITfKeystrokeMgr, reinterpret_cast<void**>(&ks))) && ks) {
                ks->UnadviseKeyEventSink(client_id_);
                ks->Release();
            }
            thread_mgr_->Release();
            thread_mgr_ = nullptr;
        }
        client_id_ = TF_CLIENTID_NULL;
        return S_OK;
    }

    // ITfKeyEventSink
    STDMETHODIMP OnSetFocus(BOOL) override {
        if (handle_) {
            HWND fg = GetForegroundWindow();
            envi_win_focus_changed(handle_, reinterpret_cast<uint64_t>(fg), "tsf-client", "ITfContext", 1);
        }
        return S_OK;
    }

    STDMETHODIMP OnTestKeyDown(ITfContext*, WPARAM wParam, LPARAM, BOOL* pfEaten) override {
        if (!pfEaten) return E_INVALIDARG;
        bool cmd = (GetKeyState(VK_CONTROL) & 0x8000) || (GetKeyState(VK_MENU) & 0x8000) ||
                   (GetKeyState(VK_LWIN) & 0x8000) || (GetKeyState(VK_RWIN) & 0x8000);
        if (cmd) {
            *pfEaten = FALSE;
            return S_OK;
        }
        bool printable = (wParam >= 0x20 && wParam <= 0x7E) || wParam == VK_BACK ||
                         wParam == VK_RETURN || wParam == VK_TAB || (wParam >= VK_OEM_1 && wParam <= VK_OEM_8);
        *pfEaten = printable ? TRUE : FALSE;
        return S_OK;
    }

    STDMETHODIMP OnKeyDown(ITfContext* ctx, WPARAM wParam, LPARAM lParam, BOOL* pfEaten) override {
        if (!pfEaten) return E_INVALIDARG;
        *pfEaten = FALSE;
        if (!handle_) return S_OK;

        uint16_t scan = static_cast<uint16_t>((lParam >> 16) & 0xFF);
        BYTE kb_state[256] = {};
        GetKeyboardState(kb_state);
        WCHAR ch_buf[4] = {};
        uint32_t scalar = 0;
        int n = ToUnicodeEx(static_cast<UINT>(wParam), scan, kb_state, ch_buf, 4, 0x04, GetKeyboardLayout(0));
        if (n >= 1) {
            scalar = static_cast<uint32_t>(ch_buf[0]);
        }
        uint8_t mods = ((kb_state[VK_SHIFT] & 0x80) ? 1 : 0) |
                       ((kb_state[VK_CONTROL] & 0x80) ? 2 : 0) |
                       ((kb_state[VK_MENU] & 0x80) ? 4 : 0);
        EnViWinResult res = envi_win_handle_key(
            handle_, scan, static_cast<uint16_t>(wParam), scalar, mods, GetTickCount64(), 1, 0);
        std::wstring text = utf8_to_wide(res.text_utf8);
        if (res.text_utf8 != nullptr) {
            envi_win_free_string(res.text_utf8);
        }
        if (ctx != nullptr && !text.empty() &&
            (res.kind == ENVI_WIN_TSF_COMMIT_COMPOSITION || res.kind == ENVI_WIN_SAFE_COMMIT_UNICODE ||
             res.kind == ENVI_WIN_TSF_UPDATE_COMPOSITION)) {
            CEvEditSession* sess = new CEvEditSession(ctx, std::move(text));
            HRESULT hr_sess = S_OK;
            ctx->RequestEditSession(client_id_, sess, TF_ES_ASYNCDONTCARE | TF_ES_READWRITE, &hr_sess);
            sess->Release();
        }
        *pfEaten = (res.kind != ENVI_WIN_PASS_THROUGH && res.kind != ENVI_WIN_UIPI_ELEVATED_PASS_THROUGH) ? TRUE : FALSE;
        return S_OK;
    }

    STDMETHODIMP OnTestKeyUp(ITfContext*, WPARAM, LPARAM, BOOL* pfEaten) override {
        if (pfEaten) *pfEaten = FALSE;
        return S_OK;
    }
    STDMETHODIMP OnKeyUp(ITfContext*, WPARAM, LPARAM, BOOL* pfEaten) override {
        if (pfEaten) *pfEaten = FALSE;
        return S_OK;
    }
    STDMETHODIMP OnPreservedKey(ITfContext*, REFGUID, BOOL* pfEaten) override {
        if (pfEaten) *pfEaten = FALSE;
        return S_OK;
    }

private:
    std::atomic<ULONG> ref_count_;
    TfClientId client_id_;
    ITfThreadMgr* thread_mgr_;
    EnViWinHandle* handle_;
};

class CEvClassFactory final : public IClassFactory {
public:
    CEvClassFactory() : ref_count_(1) { ++g_dll_refs; }
    ~CEvClassFactory() { --g_dll_refs; }
    STDMETHODIMP QueryInterface(REFIID riid, void** ppv) override {
        if (!ppv) return E_INVALIDARG;
        *ppv = nullptr;
        if (IsEqualIID(riid, IID_IUnknown) || IsEqualIID(riid, IID_IClassFactory)) {
            *ppv = static_cast<IClassFactory*>(this);
            AddRef();
            return S_OK;
        }
        return E_NOINTERFACE;
    }
    STDMETHODIMP_(ULONG) AddRef() override { return ++ref_count_; }
    STDMETHODIMP_(ULONG) Release() override {
        ULONG c = --ref_count_;
        if (c == 0) delete this;
        return c;
    }
    STDMETHODIMP CreateInstance(IUnknown* outer, REFIID riid, void** ppv) override {
        if (outer) return CLASS_E_NOAGGREGATION;
        CEvTextService* svc = new CEvTextService();
        HRESULT hr = svc->QueryInterface(riid, ppv);
        svc->Release();
        return hr;
    }
    STDMETHODIMP LockServer(BOOL lock) override {
        if (lock) ++g_dll_refs;
        else --g_dll_refs;
        return S_OK;
    }

private:
    std::atomic<ULONG> ref_count_;
};

extern "C" HRESULT STDAPICALLTYPE DllGetClassObject(REFCLSID rclsid, REFIID riid, void** ppv) {
    if (!IsEqualCLSID(rclsid, CLSID_EnViTextService)) return CLASS_E_CLASSNOTAVAILABLE;
    CEvClassFactory* f = new CEvClassFactory();
    HRESULT hr = f->QueryInterface(riid, ppv);
    f->Release();
    return hr;
}

extern "C" HRESULT STDAPICALLTYPE DllCanUnloadNow() {
    return g_dll_refs.load() == 0 ? S_OK : S_FALSE;
}
