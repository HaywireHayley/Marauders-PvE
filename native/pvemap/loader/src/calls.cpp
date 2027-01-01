// Find an object by path and call one of its reflected functions, marshalling PveValue into the parameter buffer.
#include "calls.hpp"

#include <cstring>
#include <set>
#include <unordered_map>
#include <vector>
#include <windows.h>

#include <DynamicOutput/DynamicOutput.hpp>
#include <Unreal/FProperty.hpp>
#include <Unreal/NameTypes.hpp>
#include <Unreal/FString.hpp>
#include <Unreal/FText.hpp>
#include <Unreal/Property/FArrayProperty.hpp>
#include <Unreal/Property/FNameProperty.hpp>
#include <Unreal/UObjectArray.hpp>
#include <Unreal/Property/FBoolProperty.hpp>
#include <Unreal/Property/FEnumProperty.hpp>
#include <Unreal/Property/FObjectProperty.hpp>
#include <Unreal/Property/FStrProperty.hpp>
#include <Unreal/Property/FStructProperty.hpp>
#include <Unreal/Property/FTextProperty.hpp>
#include <Unreal/Property/NumericPropertyTypes.hpp>
#include <Unreal/UFunction.hpp>
#include <Unreal/UClass.hpp>
#include <Unreal/UObject.hpp>
#include <Unreal/UScriptStruct.hpp>
#include <Unreal/UObjectGlobals.hpp>

using namespace RC;
using namespace RC::Unreal;

namespace pve
{
    std::wstring widen(PveStr text)
    {
        if (!text.ptr || !text.len) return {};
        const int n = MultiByteToWideChar(CP_UTF8, 0, text.ptr, static_cast<int>(text.len), nullptr, 0);
        std::wstring out(n, L'\0');
        MultiByteToWideChar(CP_UTF8, 0, text.ptr, static_cast<int>(text.len), out.data(), n);
        return out;
    }

    std::string narrow(const std::wstring& text)
    {
        const int n = WideCharToMultiByte(CP_UTF8, 0, text.data(), static_cast<int>(text.size()), nullptr, 0, nullptr, nullptr);
        std::string out(n, '\0');
        WideCharToMultiByte(CP_UTF8, 0, text.data(), static_cast<int>(text.size()), out.data(), n, nullptr, nullptr);
        return out;
    }

    void log_line(const std::wstring& line)
    {
        Output::send<LogLevel::Default>(STR("[PvEMap] {}\n"), line);
    }

    PveObj find_object(PveStr path)
    {
        const std::wstring name = widen(path);
        return reinterpret_cast<PveObj>(UObjectGlobals::StaticFindObject<UObject*>(nullptr, nullptr, name.c_str()));
    }

    // the function's real parameter list, once per function, so a wrong call can be put right from the log
    static void log_parameters(UFunction* fn)
    {
        static std::set<UFunction*> logged;
        if (!logged.insert(fn).second) return;
        std::wstring line = fn->GetFullName() + L" takes:";
        for (FProperty* p : fn->ForEachProperty())
        {
            if (!p->HasAnyPropertyFlags(CPF_Parm)) continue;
            line += L" " + p->GetClass().GetName() + L" " + p->GetName();
            if (p->HasAnyPropertyFlags(CPF_ReturnParm)) line += L" (return)";
            line += L";";
        }
        log_line(line);
    }

    struct Found
    {
        FProperty* property{};
        void* at{};
    };

    // "Slot.Padding.Left": each step but the last goes into a struct, or into the object a property points at
    static int32_t find_in(UStruct* type, uint8_t* container, const std::wstring& path, Found& found)
    {
        for (size_t start = 0;;)
        {
            const size_t dot = path.find(L'.', start);
            const std::wstring part = path.substr(start, dot - start);
            FProperty* property = nullptr;
            for (FProperty* p : type->ForEachPropertyInChain())
            {
                if (p->GetName() == part)
                {
                    property = p;
                    break;
                }
            }
            if (!property) return PVE_NO_FUNCTION;
            void* at = property->ContainerPtrToValuePtr<void>(container);
            if (dot == std::wstring::npos)
            {
                found = {property, at};
                return PVE_OK;
            }
            if (auto* s = CastField<FStructProperty>(property))
            {
                type = s->GetStruct();
                container = static_cast<uint8_t*>(at);
            }
            else if (CastField<FObjectProperty>(property))
            {
                UObject* next = *static_cast<UObject**>(at);
                if (!next) return PVE_NO_OBJECT;
                type = next->GetClassPrivate();
                container = reinterpret_cast<uint8_t*>(next);
            }
            else
            {
                return PVE_ARG_TYPE;
            }
            start = dot + 1;
        }
    }

    static int32_t find_property(PveObj self, const std::wstring& path, Found& found)
    {
        auto* object = reinterpret_cast<UObject*>(self);
        if (!object) return PVE_NO_OBJECT;
        return find_in(object->GetClassPrivate(), reinterpret_cast<uint8_t*>(object), path, found);
    }

    // byte and enum properties: one byte, or four
    static void write_int(FProperty* p, void* at, int64_t value)
    {
        if (p->GetElementSize() == 1) *static_cast<uint8_t*>(at) = static_cast<uint8_t>(value);
        else *static_cast<int32_t*>(at) = static_cast<int32_t>(value);
    }

    static bool fill_at(FProperty* p, void* at, const PveValue& value)
    {
        if (value.kind == PVE_PROP)
        {
            Found from;
            if (find_property(value.v.prop->obj, widen(value.v.prop->path), from) != PVE_OK) return false;
            if (p->GetElementSize() != from.property->GetElementSize()) return false;
            auto* to_struct = CastField<FStructProperty>(p);
            auto* from_struct = CastField<FStructProperty>(from.property);
            if (to_struct || from_struct)
            {
                if (!to_struct || !from_struct || to_struct->GetStruct() != from_struct->GetStruct()) return false;
            }
            else if (p->GetClass().GetName() != from.property->GetClass().GetName())
            {
                return false;
            }
            p->CopyCompleteValue(at, from.at);
            return true;
        }
        if (CastField<FObjectProperty>(p) && (value.kind == PVE_OBJ || value.kind == PVE_NONE))
        {
            *static_cast<UObject**>(at) = value.kind == PVE_OBJ ? reinterpret_cast<UObject*>(value.v.obj) : nullptr;
        }
        else if (auto* b = CastField<FBoolProperty>(p); b && value.kind == PVE_BOOL)
        {
            b->SetPropertyValue(at, value.v.i != 0);
        }
        else if ((CastField<FByteProperty>(p) || CastField<FEnumProperty>(p)) && value.kind == PVE_INT)
        {
            write_int(p, at, value.v.i);
        }
        else if (CastField<FNameProperty>(p) && value.kind == PVE_STR)
        {
            *static_cast<FName*>(at) = FName(widen(value.v.str).c_str(), FNAME_Add);
        }
        else if (CastField<FTextProperty>(p) && value.kind == PVE_STR)
        {
            *static_cast<FText*>(at) = FText(widen(value.v.str).c_str());
        }
        else if (CastField<FStructProperty>(p) && value.kind == PVE_VEC2 && p->GetElementSize() == 8)
        {
            std::memcpy(at, &value.v.i, 8);
        }
        else if (CastField<FStructProperty>(p) && value.kind == PVE_VEC3 && p->GetElementSize() == 12)
        {
            std::memcpy(at, value.v.vec, 12);
        }
        else if (CastField<FStructProperty>(p) && value.kind == PVE_VEC4 && p->GetElementSize() == 16)
        {
            std::memcpy(at, value.v.vec, 16);
        }
        else if (CastField<FIntProperty>(p) && value.kind == PVE_INT)
        {
            *static_cast<int32_t*>(at) = static_cast<int32_t>(value.v.i);
        }
        else if (CastField<FFloatProperty>(p) && value.kind == PVE_FLOAT)
        {
            *static_cast<float*>(at) = static_cast<float>(value.v.f);
        }
        else if ((p->GetClass().GetName() == STR("SoftObjectProperty") || p->GetClass().GetName() == STR("SoftClassProperty")) && value.kind == PVE_STR)
        {
            // FSoftObjectPtr: a weak pointer (none yet, index -1), a tag, then the path as a name and a sub-path
            auto* soft = static_cast<uint8_t*>(at);
            *reinterpret_cast<int32_t*>(soft) = -1;
            *reinterpret_cast<FName*>(soft + 0x10) = FName(widen(value.v.str).c_str(), FNAME_Add);
        }
        else if (CastField<FStrProperty>(p) && value.kind == PVE_STR)
        {
            *static_cast<FString*>(at) = FString(widen(value.v.str).c_str());
        }
        else
        {
            return false;
        }
        return true;
    }

    static bool fill(FProperty* p, uint8_t* buffer, const PveValue& value)
    {
        return fill_at(p, p->ContainerPtrToValuePtr<void>(buffer), value);
    }

    // a returned string lives here until the next one
    static void give_string(const std::wstring& text, PveValue* ret)
    {
        static thread_local std::string kept;
        kept = narrow(text);
        ret->kind = PVE_STR;
        ret->v.str = PveStr{kept.data(), kept.size()};
    }

    static int32_t read_at(FProperty* p, void* at, PveValue* ret)
    {
        if (CastField<FObjectProperty>(p))
        {
            ret->kind = PVE_OBJ;
            ret->v.obj = reinterpret_cast<PveObj>(*static_cast<UObject**>(at));
        }
        else if (auto* b = CastField<FBoolProperty>(p))
        {
            ret->kind = PVE_BOOL;
            ret->v.i = b->GetPropertyValue(at) ? 1 : 0;
        }
        else if (CastField<FByteProperty>(p) || CastField<FEnumProperty>(p))
        {
            ret->kind = PVE_INT;
            ret->v.i = p->GetElementSize() == 1 ? *static_cast<uint8_t*>(at) : *static_cast<int32_t*>(at);
        }
        else if (CastField<FIntProperty>(p))
        {
            ret->kind = PVE_INT;
            ret->v.i = *static_cast<int32_t*>(at);
        }
        else if (CastField<FFloatProperty>(p))
        {
            ret->kind = PVE_FLOAT;
            ret->v.f = *static_cast<float*>(at);
        }
        else if (CastField<FStructProperty>(p) && p->GetElementSize() == 8)
        {
            ret->kind = PVE_VEC2;
            std::memcpy(&ret->v.i, at, 8);
        }
        else if (CastField<FNameProperty>(p))
        {
            give_string(static_cast<FName*>(at)->ToString(), ret);
        }
        else if (CastField<FStructProperty>(p) && p->GetElementSize() == 12)
        {
            ret->kind = PVE_VEC3;
            std::memcpy(ret->v.vec, at, 12);
        }
        else if (CastField<FTextProperty>(p))
        {
            give_string(static_cast<FText*>(at)->ToString(), ret);
        }
        else if (CastField<FStrProperty>(p))
        {
            // an empty FString has no characters at all
            const wchar_t* text = static_cast<FString*>(at)->GetCharArray();
            give_string(text ? text : STR(""), ret);
        }
        else
        {
            return PVE_RET_TYPE; // other types are not returned yet
        }
        return PVE_OK;
    }

    static std::wstring widen_value(const PveValue& value)
    {
        if (value.kind == PVE_STR) return widen(value.v.str);
        if (value.kind == PVE_OBJ && value.v.obj) return reinterpret_cast<UObject*>(value.v.obj)->GetPathName();
        if (value.kind == PVE_INT || value.kind == PVE_BOOL) return std::to_wstring(value.v.i);
        if (value.kind == PVE_FLOAT) return std::to_wstring(value.v.f);
        if (value.kind == PVE_VEC3)
        {
            return std::to_wstring(value.v.vec[0]) + L' ' + std::to_wstring(value.v.vec[1]) + L' ' + std::to_wstring(value.v.vec[2]);
        }
        return {};
    }

    static std::wstring text_of(FProperty* p, void* at)
    {
        if (auto* array = CastField<FArrayProperty>(p))
        {
            // FScriptArray: the elements, how many, room for how many
            auto* data = *static_cast<uint8_t**>(at);
            const int32_t count = *reinterpret_cast<int32_t*>(static_cast<uint8_t*>(at) + sizeof(void*));
            FProperty* inner = array->GetInner();
            std::wstring out;
            for (int32_t i = 0; i < count; ++i)
            {
                if (i) out += L',';
                out += text_of(inner, data + i * inner->GetElementSize());
            }
            return out;
        }
        PveValue value{};
        if (read_at(p, at, &value) != PVE_OK) return {};
        return widen_value(value);
    }

    // each element's fields, a struct's or an object's
    static std::wstring rows_of(FArrayProperty* array, void* at, const std::vector<std::wstring>& fields)
    {
        auto* data = *static_cast<uint8_t**>(at);
        const int32_t count = *reinterpret_cast<int32_t*>(static_cast<uint8_t*>(at) + sizeof(void*));
        FProperty* inner = array->GetInner();
        std::wstring out;
        for (int32_t i = 0; i < count; ++i)
        {
            uint8_t* element = data + i * inner->GetElementSize();
            UStruct* type = nullptr;
            uint8_t* container = element;
            if (auto* s = CastField<FStructProperty>(inner)) type = s->GetStruct();
            else if (CastField<FObjectProperty>(inner))
            {
                auto* object = *reinterpret_cast<UObject**>(element);
                if (!object) continue;
                type = object->GetClassPrivate();
                container = reinterpret_cast<uint8_t*>(object);
            }
            for (size_t f = 0; f < fields.size(); ++f)
            {
                if (f) out += L'\x1f';
                Found found;
                if (fields[f].empty()) out += text_of(inner, element);
                else if (type && find_in(type, container, fields[f], found) == PVE_OK) out += text_of(found.property, found.at);
            }
            out += L'\x1e';
        }
        return out;
    }

    int32_t list(PveObj self, PveStr source, const PveValue* args, size_t n, PveStr fields, PveValue* ret)
    {
        ret->kind = PVE_NONE;
        auto* object = reinterpret_cast<UObject*>(self);
        if (!object) return PVE_NO_OBJECT;
        std::vector<std::wstring> wanted;
        const std::wstring all = widen(fields);
        for (size_t start = 0;;)
        {
            const size_t end = all.find(L'\n', start);
            wanted.push_back(all.substr(start, end - start));
            if (end == std::wstring::npos) break;
            start = end + 1;
        }
        Found found;
        const std::wstring name = widen(source);
        if (find_property(self, name, found) == PVE_OK)
        {
            auto* array = CastField<FArrayProperty>(found.property);
            if (!array) return PVE_RET_TYPE;
            give_string(rows_of(array, found.at, wanted), ret);
            return PVE_OK;
        }
        UFunction* fn = object->GetFunctionByNameInChain(name.c_str());
        if (!fn) return PVE_NO_FUNCTION;
        std::vector<FProperty*> inputs, every;
        FProperty* result = nullptr;
        for (FProperty* p : fn->ForEachProperty())
        {
            if (!p->HasAnyPropertyFlags(CPF_Parm)) continue;
            every.push_back(p);
            if (p->HasAnyPropertyFlags(CPF_ReturnParm)) result = p;
            else inputs.push_back(p);
        }
        std::vector<std::max_align_t> storage(fn->GetPropertiesSize() / sizeof(std::max_align_t) + 2);
        auto* buffer = reinterpret_cast<uint8_t*>(storage.data());
        // the array asked for need not be given an argument: an out array is left empty for the function to fill
        for (size_t i = 0; i < n && i < inputs.size(); ++i)
        {
            if (args[i].kind != PVE_NONE && !fill(inputs[i], buffer, args[i])) { log_parameters(fn); return PVE_ARG_TYPE; }
        }
        object->ProcessEvent(fn, buffer);
        FProperty* from = result && CastField<FArrayProperty>(result) ? result : nullptr;
        for (FProperty* p : inputs)
        {
            if (!from && CastField<FArrayProperty>(p)) from = p;
        }
        int32_t status = PVE_RET_TYPE;
        if (from)
        {
            give_string(rows_of(CastField<FArrayProperty>(from), from->ContainerPtrToValuePtr<void>(buffer), wanted), ret);
            status = PVE_OK;
        }
        else
        {
            log_parameters(fn);
        }
        for (FProperty* p : every) p->DestroyValue_InContainer(buffer);
        return status;
    }

    int32_t get(PveObj self, PveStr path, PveValue* ret)
    {
        ret->kind = PVE_NONE;
        const std::wstring wanted = widen(path);
        if (wanted == L"@path")
        {
            auto* object = reinterpret_cast<UObject*>(self);
            if (!object) return PVE_NO_OBJECT;
            give_string(object->GetPathName(), ret);
            return PVE_OK;
        }
        Found found;
        const int32_t status = find_property(self, wanted, found);
        return status == PVE_OK ? read_at(found.property, found.at, ret) : status;
    }

    int32_t set(PveObj self, PveStr name, const PveValue* value)
    {
        Found found;
        const int32_t status = find_property(self, widen(name), found);
        if (status != PVE_OK) return status;
        return fill_at(found.property, found.at, *value) ? PVE_OK : PVE_ARG_TYPE;
    }

    PveObj nth(PveStr class_name, size_t index)
    {
        // one walk for a whole listing: it goes through every object
        static thread_local std::vector<UObject*> all;
        if (index == 0)
        {
            all.clear();
            // Not FindAllOf: it compares the names as text, object by object, and takes tens of milliseconds. A name
            // is compared as a number here, and each class is judged once.
            const FName wanted(widen(class_name).c_str());
            std::unordered_map<UStruct*, bool> is_one;
            UObjectGlobals::ForEachUObject([&](UObject* object, int32, int32) {
                if (!object || object->HasAnyFlags(static_cast<EObjectFlags>(RF_ClassDefaultObject | RF_ArchetypeObject)))
                    return LoopAction::Continue;
                UStruct* of = object->GetClassPrivate();
                const auto judged = is_one.find(of);
                bool match = false;
                if (judged != is_one.end()) match = judged->second;
                else
                {
                    for (UStruct* up = of; up && !match; up = up->GetSuperStruct()) match = up->GetNamePrivate() == wanted;
                    is_one.emplace(of, match);
                }
                if (match) all.push_back(object);
                return LoopAction::Continue;
            });
        }
        return index < all.size() ? reinterpret_cast<PveObj>(all[index]) : 0;
    }

    int32_t name(PveObj self, PveValue* ret)
    {
        ret->kind = PVE_NONE;
        auto* object = reinterpret_cast<UObject*>(self);
        if (!object) return PVE_NO_OBJECT;
        give_string(object->GetName(), ret);
        return PVE_OK;
    }

    // Not an FWeakObjectPtr: this UE4SS takes the object's serial number as it is, and an object the engine never
    // pointed at weakly has none (0), so it reads as dead at once (the lobby's character stands). Instead the object
    // array tells us what it frees. It may do so off the game thread, hence the lock. Not std::mutex: the headers'
    // new one crashes with an older msvcp140.dll, which is what the game gets under Wine.
    struct Held
    {
        SRWLOCK& lock;
        explicit Held(SRWLOCK& l) : lock(l) { AcquireSRWLockExclusive(&lock); }
        ~Held() { ReleaseSRWLockExclusive(&lock); }
    };

    struct Kept final : FUObjectDeleteListener
    {
        SRWLOCK lock = SRWLOCK_INIT;
        // handles are never reused, so an old one cannot resolve to a newer object
        std::unordered_map<uint64_t, UObject*> by_handle;
        std::unordered_multimap<const UObjectBase*, uint64_t> by_object;
        uint64_t last = 0;

        void NotifyUObjectDeleted(const UObjectBase* object, int32) override
        {
            const Held held(lock);
            const auto range = by_object.equal_range(object);
            for (auto it = range.first; it != range.second; ++it) by_handle.erase(it->second);
            by_object.erase(range.first, range.second);
        }

        void OnUObjectArrayShutdown() override { UObjectArray::RemoveUObjectDeleteListener(this); }
    };

    static Kept& kept()
    {
        static Kept* const all = [] {
            auto* made = new Kept; // never freed: the engine holds it
            UObjectArray::AddUObjectDeleteListener(made);
            return made;
        }();
        return *all;
    }

    uint64_t keep(PveObj self)
    {
        auto* object = reinterpret_cast<UObject*>(self);
        if (!object) return 0;
        Kept& all = kept();
        const Held held(all.lock);
        all.by_handle.emplace(++all.last, object);
        all.by_object.emplace(object, all.last);
        return all.last;
    }

    PveObj resolve(uint64_t handle)
    {
        Kept& all = kept();
        const Held held(all.lock);
        const auto found = all.by_handle.find(handle);
        if (found == all.by_handle.end()) return 0;
        // destroyed but not yet collected is as good as gone
        if (!UObjectArray::IsValid(found->second->GetObjectItem(), false)) return 0;
        return reinterpret_cast<PveObj>(found->second);
    }

    int32_t call(PveObj self, PveStr function, const PveValue* args, size_t n, PveValue* ret)
    {
        return call_out(self, function, args, n, ret, SIZE_MAX, nullptr);
    }

    int32_t call_out(PveObj self, PveStr function, const PveValue* args, size_t n, PveValue* ret, size_t out_index, PveValue* out)
    {
        ret->kind = PVE_NONE;
        if (out) out->kind = PVE_NONE;
        auto* object = reinterpret_cast<UObject*>(self);
        if (!object) return PVE_NO_OBJECT;
        UFunction* fn = object->GetFunctionByNameInChain(widen(function).c_str());
        if (!fn) return PVE_NO_FUNCTION;

        std::vector<FProperty*> inputs, all;
        FProperty* result = nullptr;
        for (FProperty* p : fn->ForEachProperty())
        {
            if (!p->HasAnyPropertyFlags(CPF_Parm)) continue;
            all.push_back(p);
            if (p->HasAnyPropertyFlags(CPF_ReturnParm)) result = p;
            else inputs.push_back(p);
        }
        if (inputs.size() != n)
        {
            log_parameters(fn);
            return PVE_ARG_COUNT;
        }

        // UE's buffers are at most 16-byte aligned
        std::vector<std::max_align_t> storage(fn->GetPropertiesSize() / sizeof(std::max_align_t) + 2);
        auto* buffer = reinterpret_cast<uint8_t*>(storage.data());
        int32_t status = PVE_OK;
        for (size_t i = 0; i < n && status == PVE_OK; ++i)
        {
            if (args[i].kind == PVE_NONE) continue; // left zeroed: null, 0, an empty string or array
            if (!fill(inputs[i], buffer, args[i])) status = PVE_ARG_TYPE;
        }
        if (status == PVE_OK)
        {
            object->ProcessEvent(fn, buffer);
            if (result) status = read_at(result, result->ContainerPtrToValuePtr<void>(buffer), ret);
            if (status == PVE_OK && out && out_index < inputs.size())
            {
                status = read_at(inputs[out_index], inputs[out_index]->ContainerPtrToValuePtr<void>(buffer), out);
            }
        }
        else
        {
            log_parameters(fn);
        }
        for (FProperty* p : all) p->DestroyValue_InContainer(buffer);
        return status;
    }
}
