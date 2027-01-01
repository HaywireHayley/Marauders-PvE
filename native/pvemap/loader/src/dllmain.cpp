// The map's C++ half, by Zer0ardiance: a UE4SS mod that loads pve_map.dll (Rust, ../../src) and gives it pve_abi.h. All
// logic is in Rust.
#include <atomic>
#include <string>
#include <vector>
#include <windows.h>

#include <Mod/CppUserModBase.hpp>
#include <Unreal/Hooks.hpp>
#include <Unreal/NameTypes.hpp>
#include <Unreal/UFunction.hpp>
#include <Unreal/UObject.hpp>

#include "calls.hpp"

using namespace RC;
using namespace RC::Unreal;

namespace
{
    struct Watch
    {
        FName class_name;
        FName function_name;
    };
    std::vector<Watch> watches; // ids are index + 1; filled only during pve_mod_init
    PveModEvent on_event = nullptr;
    bool initialising = false;

    void api_log(PveStr line) { pve::log_line(pve::widen(line)); }

    uint32_t api_watch(PveStr class_name, PveStr function_name)
    {
        if (!initialising) return 0;
        watches.push_back({FName(pve::widen(class_name).c_str(), FNAME_Add),
                           FName(pve::widen(function_name).c_str(), FNAME_Add)});
        return static_cast<uint32_t>(watches.size());
    }

    std::atomic<bool> was_down[256];

    // asked every frame, so a press is the step from up to down; another window's typing is not the game's
    int32_t api_key(int32_t vk)
    {
        if (vk < 0 || vk > 0x1ff) return 0;
        const bool held = (vk & 0x100) != 0;
        vk &= 0xff;
        const bool down = (GetAsyncKeyState(vk) & 0x8000) != 0;
        if (held ? !down : (was_down[vk].exchange(down) || !down)) return 0;
        DWORD owner = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &owner);
        return owner == GetCurrentProcessId();
    }

    // The wheel is only in the window's messages. The game thread reads them, so a hook there sees each one first.
    std::atomic<int32_t> wheel_turned;
    std::atomic<uint64_t> claimed_until;
    HHOOK message_hook = nullptr;
    constexpr uint64_t CLAIM = 200; // ms

    LRESULT CALLBACK before_message(int code, WPARAM taken, LPARAM at)
    {
        if (code >= 0 && taken == PM_REMOVE && GetTickCount64() < claimed_until)
        {
            auto* message = reinterpret_cast<MSG*>(at);
            if (message->message == WM_MOUSEWHEEL)
            {
                wheel_turned += GET_WHEEL_DELTA_WPARAM(message->wParam);
                message->message = WM_NULL; // or the game changes weapon
            }
            else if (message->message == WM_RBUTTONDOWN || message->message == WM_RBUTTONDBLCLK)
            {
                message->message = WM_NULL; // or the game takes aim
            }
        }
        return CallNextHookEx(nullptr, code, taken, at);
    }

    int32_t api_wheel()
    {
        if (!message_hook) message_hook = SetWindowsHookExW(WH_GETMESSAGE, before_message, nullptr, GetCurrentThreadId());
        claimed_until = GetTickCount64() + CLAIM;
        const int32_t notches = wheel_turned / WHEEL_DELTA;
        wheel_turned -= notches * WHEEL_DELTA;
        return notches;
    }

    const PveApi api{PVE_ABI_VERSION, api_log, pve::find_object, pve::call, api_watch,
                     pve::get, pve::set, pve::name, pve::keep, pve::resolve, pve::nth,
                     pve::call_out, pve::list, api_key, api_wheel};

    // every ProcessEvent in the game passes here: integer name compares only, no strings, no searches
    void before_process_event(UObject* context, UFunction* function, void*)
    {
        thread_local bool inside = false;
        if (inside || !context || !function) return;
        const FName name = function->GetNamePrivate();
        for (size_t i = 0; i < watches.size(); ++i)
        {
            if (!(watches[i].function_name == name)) continue;
            UObject* owner = function->GetOuterPrivate();
            if (!owner || !(watches[i].class_name == owner->GetNamePrivate())) continue;
            if (context->HasAnyFlags(RF_ClassDefaultObject)) return;
            inside = true;
            on_event(static_cast<uint32_t>(i + 1), reinterpret_cast<PveObj>(context));
            inside = false;
            return;
        }
    }

    // the folder main.dll was loaded from
    std::wstring dll_folder()
    {
        HMODULE module = nullptr;
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                           reinterpret_cast<LPCWSTR>(&dll_folder), &module);
        std::wstring path(32768, L'\0');
        path.resize(GetModuleFileNameW(module, path.data(), static_cast<DWORD>(path.size())));
        return path.substr(0, path.find_last_of(L"\\/"));
    }

    void start_rust()
    {
        const std::wstring folder = dll_folder();
        HMODULE rust = LoadLibraryW((folder + L"\\pve_map.dll").c_str());
        if (!rust)
        {
            pve::log_line(L"pve_map.dll is missing or will not load: the mod is off");
            return;
        }
        auto init = reinterpret_cast<PveModInit>(GetProcAddress(rust, "pve_mod_init"));
        on_event = reinterpret_cast<PveModEvent>(GetProcAddress(rust, "pve_mod_event"));
        if (!init || !on_event)
        {
            pve::log_line(L"pve_map.dll has no pve_mod_init/pve_mod_event: the mod is off");
            return;
        }
        const std::string dir = pve::narrow(folder);
        initialising = true;
        const int32_t status = init(&api, PveStr{dir.data(), dir.size()});
        initialising = false;
        if (status != 0 || watches.empty())
        {
            pve::log_line(L"pve_map.dll did not start (a stale build?): the mod is off");
            return;
        }
        Hook::RegisterProcessEventPreCallback(before_process_event);
        pve::log_line(L"loaded");
    }
}

class PvEMap : public CppUserModBase
{
  public:
    PvEMap()
    {
        ModName = STR("PvEMap");
        ModVersion = STR("0.1");
        ModDescription = STR("Marauders PvE: the raid map");
        ModAuthors = STR("Zer0ardiance");
    }

    auto on_unreal_init() -> void override
    {
        static bool started = false;
        if (!started)
        {
            started = true;
            start_rust();
        }
    }
};

extern "C"
{
    __declspec(dllexport) CppUserModBase* start_mod() { return new PvEMap(); }
    __declspec(dllexport) void uninstall_mod(CppUserModBase* mod) { delete mod; }
}
