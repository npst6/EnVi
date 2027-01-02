// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Mô-đun C++ native cho fcitx5 (envi.so), gọi chung tiến trình `ev-ime-daemon` qua pipe; bộ lõi gõ chạy ngoại tuyến.
//
// UNVERIFIED_ON_HOST: CI chỉ biên dịch tệp này; chưa ai gõ thật qua fcitx5. Sửa đổi 02/01/2027: riêng
// lớp `DaemonPipe` (kiểm tiến trình con còn sống, gửi lại FOCUS sau khi dựng lại, tham số
// `--frontend=fcitx5`) đã biên dịch rời và chạy với bộ lõi thật trên macOS; phần gọi API fcitx5
// (`sanitizeApp` trong `activate`) chưa được biên dịch trên máy viết ra nó.

#include <fcitx-utils/capabilityflags.h>
#include <fcitx/addonfactory.h>
#include <fcitx/addoninstance.h>
#include <fcitx/addonmanager.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputmethodengine.h>
#include <fcitx/inputpanel.h>
#include <fcitx/instance.h>
#include <fcitx/text.h>

#include <csignal>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <poll.h>
#include <string>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

namespace envi {

class DaemonPipe {
public:
    DaemonPipe() = default;
    ~DaemonPipe() { close(); }

    bool ensureRunning() {
        if (pid_ > 0 && in_fp_ && out_fp_) {
            // Ống còn mở không có nghĩa là bộ lõi còn sống: nó có thể đã thoát hoặc bị hệ thống diệt.
            // Trước 02/01/2027 chỗ này không kiểm, nên ghi tiếp vào ống của tiến trình đã chết.
            if (waitpid(pid_, nullptr, WNOHANG) == 0) {
                return true;
            }
            // Tiến trình con đã được thu dọn ở lời gọi trên: không gửi tín hiệu tới mã tiến trình cũ, và
            // không ghi QUIT vào ống không còn ai đọc (ghi vào đó sinh SIGPIPE).
            pid_ = -1;
            if (in_fp_) {
                std::fclose(in_fp_);
                in_fp_ = nullptr;
            }
        }
        close();
        int to_child[2];
        int from_child[2];
        if (pipe(to_child) != 0) {
            return false;
        }
        if (pipe(from_child) != 0) {
            ::close(to_child[0]);
            ::close(to_child[1]);
            return false;
        }
        pid_t pid = fork();
        if (pid < 0) {
            ::close(to_child[0]);
            ::close(to_child[1]);
            ::close(from_child[0]);
            ::close(from_child[1]);
            return false;
        }
        if (pid == 0) {
            dup2(to_child[0], STDIN_FILENO);
            dup2(from_child[1], STDOUT_FILENO);
            ::close(to_child[0]);
            ::close(to_child[1]);
            ::close(from_child[0]);
            ::close(from_child[1]);
            // Cho bộ lõi biết khung bộ gõ đang gọi nó; bản cũ bỏ qua tham số lạ nên vẫn chạy.
            const char *home = std::getenv("HOME");
            if (home && home[0] != '\0') {
                std::string local = std::string(home) + "/.local/bin/ev-ime-daemon";
                execl(local.c_str(), "ev-ime-daemon", "--frontend=fcitx5", static_cast<char *>(nullptr));
            }
            execlp("ev-ime-daemon", "ev-ime-daemon", "--frontend=fcitx5", static_cast<char *>(nullptr));
            _exit(127);
        }
        ::close(to_child[0]);
        ::close(from_child[1]);
        pid_ = pid;
        in_fp_ = fdopen(to_child[1], "w");
        out_fp_ = fdopen(from_child[0], "r");
        if (!in_fp_ || !out_fp_) {
            close();
            return false;
        }
        // Bộ lõi mới không biết đang ở ô nào (ô mật khẩu, phiên từ xa): lệnh kế tiếp phải gửi lại FOCUS.
        respawned_ = spawned_before_;
        spawned_before_ = true;
        return true;
    }

    static std::string unescapeIpc(const std::string &s) {
        std::string out;
        out.reserve(s.size());
        for (size_t i = 0; i < s.size(); ++i) {
            if (s[i] == '\\' && i + 1 < s.size()) {
                char n = s[++i];
                if (n == 'n') out.push_back('\n');
                else if (n == 'r') out.push_back('\r');
                else if (n == '\\') out.push_back('\\');
                else { out.push_back('\\'); out.push_back(n); }
            } else {
                out.push_back(s[i]);
            }
        }
        return out;
    }

    std::string query(const std::string &cmd) {
        if (!ensureRunning()) {
            return "PASS";
        }
        if (respawned_) {
            respawned_ = false;
            if (!last_focus_.empty() && cmd != last_focus_) {
                exchange(last_focus_);
                if (!in_fp_ || !out_fp_) {
                    return "PASS";
                }
            }
        }
        return exchange(cmd);
    }

    void close() {
        if (in_fp_) {
            std::fputs("QUIT\n", in_fp_);
            std::fflush(in_fp_);
            std::fclose(in_fp_);
            in_fp_ = nullptr;
        }
        if (out_fp_) {
            std::fclose(out_fp_);
            out_fp_ = nullptr;
        }
        if (pid_ > 0) {
            kill(pid_, SIGTERM);
            for (int i = 0; i < 5; ++i) {
                if (waitpid(pid_, nullptr, WNOHANG) != 0) break;
                usleep(10000);
            }
            waitpid(pid_, nullptr, WNOHANG);
            pid_ = -1;
        }
    }

    void setLastFocus(const std::string &cmd) { last_focus_ = cmd; }

private:
    // Gửi một lệnh và đọc một dòng trả lời; ống hỏng hoặc quá 600 ms thì đóng bộ lõi và trả "PASS".
    std::string exchange(const std::string &cmd) {
        if (std::fprintf(in_fp_, "%s\n", cmd.c_str()) < 0 || std::fflush(in_fp_) != 0) {
            close();
            return "PASS";
        }
        std::string out;
        char buf[1024];
        struct pollfd pfd;
        pfd.fd = fileno(out_fp_);
        pfd.events = POLLIN;
        pfd.revents = 0;
        if (poll(&pfd, 1, 600) <= 0 || !(pfd.revents & POLLIN)) {
            close();
            return "PASS";
        }
        while (std::fgets(buf, sizeof(buf), out_fp_)) {
            out.append(buf);
            if (!out.empty() && out.back() == '\n') {
                break;
            }
            if (out.size() > 16384) {
                break;
            }
        }
        if (out.empty()) {
            close();
            return "PASS";
        }
        while (!out.empty() && (out.back() == '\n' || out.back() == '\r')) {
            out.pop_back();
        }
        return out;
    }

    pid_t pid_ = -1;
    FILE *in_fp_ = nullptr;
    FILE *out_fp_ = nullptr;
    bool spawned_before_ = false;
    bool respawned_ = false;
    std::string last_focus_;
};

class EnViEngine final : public fcitx::InputMethodEngineV2 {
public:
    explicit EnViEngine(fcitx::Instance *instance) : instance_(instance) {}

    static bool isRemoteProgram(const std::string &prog) {
        std::string lower = prog;
        for (char &c : lower) {
            if (c >= 'A' && c <= 'Z') c = static_cast<char>(c - 'A' + 'a');
        }
        static const char *kRemote[] = {
            "rustdesk", "anydesk", "teamviewer", "remmina", "freerdp",
            "vnc", "parsec", "moonlight", "sunshine", "wayvnc", "remotedesktop",
            "splashtop", "todesk", "sunlogin", "ultraviewer", "nomachine"};
        for (const char *kw : kRemote) {
            if (lower.find(kw) != std::string::npos) return true;
        }
        return false;
    }

    // Giao thức với bộ lõi ngăn cách bằng dấu cách: tên chương trình có khoảng trắng hay ký tự điều
    // khiển sẽ đẩy lệch hai cờ "ô mật khẩu" và "từ xa" đứng sau nó (rà soát 02/01/2027).
    static std::string sanitizeApp(const std::string &prog) {
        std::string out;
        out.reserve(prog.size());
        for (char c : prog) {
            unsigned char u = static_cast<unsigned char>(c);
            out.push_back((u <= 0x20 || u == 0x7F) ? '-' : c);
        }
        return out.empty() ? std::string("fcitx5") : out;
    }

    void flushPreedit(fcitx::InputContext *ic) {
        if (!preedit_.empty()) {
            ic->commitString(preedit_);
            preedit_.clear();
        }
        ic->inputPanel().reset();
        ic->updatePreedit();
    }

    void activate(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        auto *ic = event.inputContext();
        bool isPassword = ic->capabilityFlags().test(fcitx::CapabilityFlag::Password);
        std::string app = sanitizeApp(ic->program());
        bool isRemote = isRemoteProgram(app);
        std::string focusCmd = "FOCUS " + app + (isPassword ? " 1 " : " 0 ") + (isRemote ? "1" : "0");
        daemon_.setLastFocus(focusCmd);
        daemon_.query(focusCmd);
    }

    void deactivate(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        flushPreedit(event.inputContext());
        daemon_.query("RESET");
    }

    void reset(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        flushPreedit(event.inputContext());
        daemon_.query("RESET");
    }

    void keyEvent(const fcitx::InputMethodEntry &, fcitx::KeyEvent &keyEvent) override {
        if (keyEvent.isRelease()) {
            return;
        }
        auto *ic = keyEvent.inputContext();
        if (ic->capabilityFlags().test(fcitx::CapabilityFlag::Password)) {
            return;
        }
        auto key = keyEvent.key();
        if (key.states().testAny(fcitx::KeyStates{
                fcitx::KeyState::Ctrl, fcitx::KeyState::Alt, fcitx::KeyState::Super})) {
            flushPreedit(ic);
            daemon_.query("RESET");
            return;
        }
        std::string resp = "PASS";
        if (key.check(FcitxKey_BackSpace)) {
            resp = daemon_.query("BACKSPACE");
        } else if (key.check(FcitxKey_space)) {
            resp = daemon_.query("SPACE");
        } else if (key.check(FcitxKey_Return) || key.check(FcitxKey_KP_Enter) || key.check(FcitxKey_Tab)) {
            if (!preedit_.empty()) {
                std::string cmd = key.check(FcitxKey_Tab) ? "TAB" : "ENTER";
                std::string r = daemon_.query(cmd);
                if (r.rfind("COMMIT|", 0) == 0) {
                    preedit_.clear();
                    ic->inputPanel().reset();
                    ic->updatePreedit();
                    std::string committed = DaemonPipe::unescapeIpc(r.substr(7));
                    if (!committed.empty()) ic->commitString(committed);
                } else {
                    flushPreedit(ic);
                    daemon_.query("RESET");
                }
            } else {
                daemon_.query("RESET");
            }
            return;
        } else if (key.check(FcitxKey_Escape)) {
            if (!preedit_.empty()) {
                resp = daemon_.query("ESCAPE");
            } else {
                daemon_.query("RESET");
                return;
            }
        } else if (key.check(FcitxKey_Delete) || key.check(FcitxKey_Left) || key.check(FcitxKey_Right)
                   || key.check(FcitxKey_Up) || key.check(FcitxKey_Down) || key.check(FcitxKey_Home)
                   || key.check(FcitxKey_End)) {
            flushPreedit(ic);
            daemon_.query("RESET");
            return;
        } else {
            uint32_t chr = fcitx::Key::keySymToUnicode(key.sym());
            if (chr >= 0x20 && chr < 0x7F) {
                std::string cmd = "CHAR ";
                cmd.push_back(static_cast<char>(chr));
                resp = daemon_.query(cmd);
            }
        }
        if (resp.rfind("PREEDIT|", 0) == 0) {
            preedit_ = DaemonPipe::unescapeIpc(resp.substr(8));
            fcitx::Text preedit;
            preedit.append(preedit_, fcitx::TextFormatFlag::Underline);
            ic->inputPanel().setClientPreedit(preedit);
            ic->updatePreedit();
            keyEvent.filterAndAccept();
        } else if (resp.rfind("COMMIT_CURSOR|", 0) == 0) {
            std::string body = resp.substr(14);
            size_t sep = body.find('|');
            int left = 0;
            std::string text;
            if (sep != std::string::npos) {
                left = std::atoi(body.substr(0, sep).c_str());
                text = DaemonPipe::unescapeIpc(body.substr(sep + 1));
            }
            preedit_.clear();
            ic->inputPanel().reset();
            ic->updatePreedit();
            if (!text.empty()) {
                ic->commitString(text);
            }
            for (int i = 0; i < left && i < 64; ++i) {
                ic->forwardKey(fcitx::Key(FcitxKey_Left), false);
                ic->forwardKey(fcitx::Key(FcitxKey_Left), true);
            }
            keyEvent.filterAndAccept();
        } else if (resp.rfind("COMMIT|", 0) == 0) {
            preedit_.clear();
            ic->inputPanel().reset();
            ic->updatePreedit();
            ic->commitString(DaemonPipe::unescapeIpc(resp.substr(7)));
            keyEvent.filterAndAccept();
        } else if (resp == "HIDE") {
            preedit_.clear();
            ic->inputPanel().reset();
            ic->updatePreedit();
            keyEvent.filterAndAccept();
        } else if (resp == "NOOP") {
            keyEvent.filterAndAccept();
        }
    }

private:
    fcitx::Instance *instance_;
    DaemonPipe daemon_;
    std::string preedit_;
};

class EnViEngineFactory final : public fcitx::AddonFactory {
public:
    fcitx::AddonInstance *create(fcitx::AddonManager *manager) override {
        return new EnViEngine(manager->instance());
    }
};

} // namespace envi

FCITX_ADDON_FACTORY(envi::EnViEngineFactory);        if (in_fp_) {
            std::fputs("QUIT\n", in_fp_);
            std::fflush(in_fp_);
            std::fclose(in_fp_);
            in_fp_ = nullptr;
        }
        if (out_fp_) {
            std::fclose(out_fp_);
            out_fp_ = nullptr;
        }
        if (pid_ > 0) {
            kill(pid_, SIGTERM);
            for (int i = 0; i < 5; ++i) {
                if (waitpid(pid_, nullptr, WNOHANG) != 0) break;
                usleep(10000);
            }
            waitpid(pid_, nullptr, WNOHANG);
            pid_ = -1;
        }
    }

    void setLastFocus(const std::string &cmd) { last_focus_ = cmd; }
    bool wasRespawned() {
        bool r = respawned_;
        respawned_ = false;
        return r;
    }
    const std::string &lastFocus() const { return last_focus_; }

private:
    pid_t pid_ = -1;
    FILE *in_fp_ = nullptr;
    FILE *out_fp_ = nullptr;
    bool respawned_ = false;
    std::string last_focus_;
};

class EnViEngine final : public fcitx::InputMethodEngineV2 {
public:
    explicit EnViEngine(fcitx::Instance *instance) : instance_(instance) {}

    static bool isRemoteProgram(const std::string &prog) {
        std::string lower = prog;
        for (char &c : lower) {
            if (c >= 'A' && c <= 'Z') c = static_cast<char>(c - 'A' + 'a');
        }
        static const char *kRemote[] = {
            "rustdesk", "anydesk", "teamviewer", "remmina", "freerdp",
            "vnc", "parsec", "moonlight", "sunshine", "wayvnc", "remotedesktop",
            "splashtop", "todesk", "sunlogin", "ultraviewer", "nomachine"};
        for (const char *kw : kRemote) {
            if (lower.find(kw) != std::string::npos) return true;
        }
        return false;
    }

    void flushPreedit(fcitx::InputContext *ic) {
        if (!preedit_.empty()) {
            ic->commitString(preedit_);
            preedit_.clear();
        }
        ic->inputPanel().reset();
        ic->updatePreedit();
    }

    void activate(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        auto *ic = event.inputContext();
        bool isPassword = ic->capabilityFlags().test(fcitx::CapabilityFlag::Password);
        std::string app = ic->program().empty() ? "fcitx5" : ic->program();
        bool isRemote = isRemoteProgram(app);
        std::string focusCmd = "FOCUS " + app + (isPassword ? " 1 " : " 0 ") + (isRemote ? "1" : "0");
        daemon_.setLastFocus(focusCmd);
        daemon_.query(focusCmd);
    }

    void deactivate(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        flushPreedit(event.inputContext());
        daemon_.query("RESET");
    }

    void reset(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        flushPreedit(event.inputContext());
        daemon_.query("RESET");
    }

    void keyEvent(const fcitx::InputMethodEntry &, fcitx::KeyEvent &keyEvent) override {
        if (keyEvent.isRelease()) {
            return;
        }
        auto *ic = keyEvent.inputContext();
        if (ic->capabilityFlags().test(fcitx::CapabilityFlag::Password)) {
            return;
        }
        auto key = keyEvent.key();
        if (key.states().testAny(fcitx::KeyStates{
                fcitx::KeyState::Ctrl, fcitx::KeyState::Alt, fcitx::KeyState::Super})) {
            flushPreedit(ic);
            daemon_.query("RESET");
            return;
        }
        std::string resp = "PASS";
        if (key.check(FcitxKey_BackSpace)) {
            resp = daemon_.query("BACKSPACE");
        } else if (key.check(FcitxKey_space)) {
            resp = daemon_.query("SPACE");
        } else if (key.check(FcitxKey_Return) || key.check(FcitxKey_KP_Enter) || key.check(FcitxKey_Tab)) {
            if (!preedit_.empty()) {
                std::string cmd = key.check(FcitxKey_Tab) ? "TAB" : "ENTER";
                std::string r = daemon_.query(cmd);
                if (r.rfind("COMMIT|", 0) == 0) {
                    preedit_.clear();
                    ic->inputPanel().reset();
                    ic->updatePreedit();
                    std::string committed = DaemonPipe::unescapeIpc(r.substr(7));
                    if (!committed.empty()) ic->commitString(committed);
                } else {
                    flushPreedit(ic);
                    daemon_.query("RESET");
                }
            } else {
                daemon_.query("RESET");
            }
            return;
        } else if (key.check(FcitxKey_Escape)) {
            if (!preedit_.empty()) {
                resp = daemon_.query("ESCAPE");
            } else {
                daemon_.query("RESET");
                return;
            }
        } else if (key.check(FcitxKey_Delete) || key.check(FcitxKey_Left) || key.check(FcitxKey_Right)
                   || key.check(FcitxKey_Up) || key.check(FcitxKey_Down) || key.check(FcitxKey_Home)
                   || key.check(FcitxKey_End)) {
            flushPreedit(ic);
            daemon_.query("RESET");
            return;
        } else {
            uint32_t chr = fcitx::Key::keySymToUnicode(key.sym());
            if (chr >= 0x20 && chr < 0x7F) {
                std::string cmd = "CHAR ";
                cmd.push_back(static_cast<char>(chr));
                resp = daemon_.query(cmd);
            }
        }
        if (resp.rfind("PREEDIT|", 0) == 0) {
            preedit_ = DaemonPipe::unescapeIpc(resp.substr(8));
            fcitx::Text preedit;
            preedit.append(preedit_, fcitx::TextFormatFlag::Underline);
            ic->inputPanel().setClientPreedit(preedit);
            ic->updatePreedit();
            keyEvent.filterAndAccept();
        } else if (resp.rfind("COMMIT_CURSOR|", 0) == 0) {
            std::string body = resp.substr(14);
            size_t sep = body.find('|');
            int left = 0;
            std::string text;
            if (sep != std::string::npos) {
                left = std::atoi(body.substr(0, sep).c_str());
                text = DaemonPipe::unescapeIpc(body.substr(sep + 1));
            }
            preedit_.clear();
            ic->inputPanel().reset();
            ic->updatePreedit();
            if (!text.empty()) {
                ic->commitString(text);
            }
            for (int i = 0; i < left && i < 64; ++i) {
                ic->forwardKey(fcitx::Key(FcitxKey_Left), false);
                ic->forwardKey(fcitx::Key(FcitxKey_Left), true);
            }
            keyEvent.filterAndAccept();
        } else if (resp.rfind("COMMIT|", 0) == 0) {
            preedit_.clear();
            ic->inputPanel().reset();
            ic->updatePreedit();
            ic->commitString(DaemonPipe::unescapeIpc(resp.substr(7)));
            keyEvent.filterAndAccept();
        } else if (resp == "HIDE") {
            preedit_.clear();
            ic->inputPanel().reset();
            ic->updatePreedit();
            keyEvent.filterAndAccept();
        } else if (resp == "NOOP") {
            keyEvent.filterAndAccept();
        }
    }

private:
    fcitx::Instance *instance_;
    DaemonPipe daemon_;
    std::string preedit_;
};

class EnViEngineFactory final : public fcitx::AddonFactory {
public:
    fcitx::AddonInstance *create(fcitx::AddonManager *manager) override {
        return new EnViEngine(manager->instance());
    }
};

} // namespace envi

FCITX_ADDON_FACTORY(envi::EnViEngineFactory);
