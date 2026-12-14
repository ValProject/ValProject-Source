#pragma once


#include <vise.h>
#include <vise/fault_guard.hpp>
#include <vise/native_registry.hpp>
#include <vise/profile.hpp>

#include <atomic>
#include <cstddef>
#include <cstdint>
#include <mutex>

namespace vise::core {

inline constexpr uint64_t text_message_add_native_hash = 0x5649534554584D31ull;  
inline constexpr const char* text_message_add_native_name = "VISE::_ADD_TEXT_MESSAGE";
inline constexpr uint32_t text_message_add_native_args = 1u;

namespace script_heap {

inline constexpr uint64_t span = 0x1000000ull;
inline constexpr uint64_t young_last = 0x1FFFFFull;
inline constexpr unsigned card_shift = 9u;
inline constexpr std::size_t heap_count = 3u;
inline constexpr uint64_t block_size = 0x4000ull;
inline constexpr std::size_t block_owner = 0x18u;
inline constexpr uint64_t block_owner_bias = 0x100ull;
inline constexpr uint64_t large_header = 0x28ull;  
inline constexpr uint64_t large_header_max = 0x100ull;
inline constexpr std::size_t large_back = 8u;
inline constexpr std::size_t large_size = 0x08u;
inline constexpr std::size_t large_owner = 0x10u;
inline constexpr std::size_t large_distance = 0x20u;
inline constexpr uint64_t large_owner_bias = 0x10D8ull;
inline constexpr std::size_t heap_young_begin = 0x48u;
inline constexpr std::size_t heap_young_end = 0x50u;
inline constexpr std::size_t heap_index = 0x3988u;

inline constexpr std::size_t class_type_id = 0x10u;

inline constexpr std::size_t array_length = 0x08u;
inline constexpr std::size_t array_capacity = 0x0Cu;
inline constexpr std::size_t array_element_size = 0x10u;
inline constexpr std::size_t array_element_class = 0x20u;
inline constexpr std::size_t array_elements = 0x28u;

inline constexpr std::size_t list_items = 0x08u;
inline constexpr std::size_t list_size = 0x10u;     
inline constexpr std::size_t list_version = 0x14u;  

inline constexpr std::size_t dictionary_buckets = 0x08u;
inline constexpr std::size_t dictionary_entries = 0x10u;
inline constexpr std::size_t dictionary_count = 0x18u;       
inline constexpr std::size_t dictionary_version = 0x1Cu;     
inline constexpr std::size_t dictionary_free_list = 0x20u;   
inline constexpr std::size_t dictionary_free_count = 0x24u;  
inline constexpr std::size_t dictionary_bytes = 0x28u;

inline constexpr std::size_t entry_size = 24u;
inline constexpr std::size_t entry_hash_code = 0u;
inline constexpr std::size_t entry_next = 4u;  
inline constexpr std::size_t entry_key = 8u;
inline constexpr std::size_t entry_value = 16u;
inline constexpr std::size_t small_entry_size = 16u;
inline constexpr std::size_t small_entry_value = 12u;

}  

inline constexpr uint64_t text_message_entries_type = 0x8E2D84BF0488A6DEull;  
inline constexpr uint64_t text_message_list_type = 0x37FBC8516B7EF210ull;     
inline constexpr uint64_t text_message_items_type = 0x8DE04D5CD9552993ull;    
inline constexpr uint32_t text_message_max_list = 4096u;
inline constexpr uint64_t text_message_lists_type = 0x04231CA283AC8A10ull;

inline constexpr uint64_t text_message_states_type = 0x2A5C6AB22D58B21Dull;         
inline constexpr uint64_t text_message_state_entries_type = 0xE8462D8A6E4526F6ull;  
inline constexpr uint64_t text_message_state_type = 0x721436B99E8A6869ull;          
inline constexpr uint64_t text_message_state_head_type = 0x0156FBFEA25D7373ull;     
inline constexpr uint64_t text_message_hash_list_type = 0x3BCBB4E9342CDD57ull;      
inline constexpr uint64_t text_message_hash_items_type = 0xFB9ED3D410EDB0D9ull;     
namespace text_message_state {
inline constexpr std::size_t head = 0x08u;
inline constexpr std::size_t first_list = 0x10u;
inline constexpr std::size_t second_list = 0x18u;
inline constexpr std::size_t bytes = 0x20u;
inline constexpr std::size_t head_index = 0x10u;   
inline constexpr std::size_t head_shared = 0x18u;  
inline constexpr std::size_t head_bytes = 0x30u;
inline constexpr std::size_t hash_list_items = 0x08u;
inline constexpr std::size_t hash_list_bytes = 0x20u;
inline constexpr std::size_t hash_bytes = 4u;
}  

inline constexpr uint64_t text_message_model_type = 0x95C0B0401FF5DD18ull;   
inline constexpr uint64_t text_message_phones_type = 0x0B62A8A5790AE3D5ull;  
inline constexpr uint64_t text_message_phone_entries_type = 0x0D8AA753B3D22566ull;
inline constexpr uint64_t text_message_character_phones_type = 0x421ADFB5D30DB480ull;
inline constexpr uint64_t text_message_character_phone_entries_type = 0xE11117B05E38B959ull;
namespace text_message_phones {
inline constexpr std::size_t model_phones = 0x08u;  
inline constexpr std::size_t model_lists = 0x10u;   
inline constexpr std::size_t model_bytes = 0x18u;
inline constexpr std::size_t max_phones = 4u;
inline constexpr uint32_t max_list = 4096u;
}  

namespace text_message_save {
inline constexpr std::size_t slot_size = 8u;
inline constexpr std::size_t slot_message = 0u;  
inline constexpr std::size_t slot_state = 4u;    
inline constexpr std::size_t owner_version = 0x08u;  
inline constexpr std::size_t owner_slots = 0x10u;    
inline constexpr std::size_t owner_bytes = 0x18u;
inline constexpr std::size_t owner_order = 0x18u;
inline constexpr std::size_t owner_order_bytes = 0x20u;
inline constexpr std::size_t order_item = 4u;
inline constexpr uint32_t max_order = 4096u;
}  
inline constexpr uint64_t text_message_save_type = 0xE9D21738E920CF31ull;        
inline constexpr uint64_t text_message_save_owner_type = 0x01822F87B44ADA98ull;  
inline constexpr uint64_t text_message_order_type = 0x6692B2969DBE7167ull;       
inline constexpr uint32_t text_message_shown_state = 0x00102010u;

namespace text_message_tables {
inline constexpr std::size_t version = 0x00u;     
inline constexpr std::size_t save_slots = 0x04u;  
inline constexpr int32_t max_save_slots = 0x100000;
inline constexpr std::size_t thread_data = 0x10u;
inline constexpr std::size_t thread_count = 0x18u;  
inline constexpr std::size_t thread_entry_size = 0x28u;
inline constexpr std::size_t thread_key = 0x00u;         
inline constexpr std::size_t thread_hash = 0x10u;        
inline constexpr std::size_t thread_first_slot = 0x20u;  
inline constexpr std::size_t thread_slot_count = 0x24u;  
inline constexpr std::size_t groups = 0x20u;       
inline constexpr std::size_t group_data = 0x28u;   
inline constexpr uint32_t max_groups = 0x10000u;
inline constexpr std::size_t slots_per_group = 16u;  
inline constexpr std::size_t slot_size = 56u;        
inline constexpr std::size_t slot_message = 0x10u;   
inline constexpr std::size_t slot_thread = 0x14u;    
inline constexpr std::size_t group_size = slots_per_group + slots_per_group * slot_size;
inline constexpr std::size_t participant_groups = 0x78u;      
inline constexpr std::size_t participant_group_data = 0x80u;  
inline constexpr std::size_t participant_slot_size = 0x18u;
inline constexpr std::size_t participant_count = 0x0Cu;  
inline constexpr std::size_t participant_items = 0x10u;
inline constexpr std::size_t participant_group_size =
    slots_per_group + slots_per_group * participant_slot_size;
inline constexpr uint32_t max_participants = 8u;
}  

struct TextMessagesGame {
    void* const* tables = nullptr;
    const void* array_type = nullptr;
    const uint64_t* heap_base = nullptr;
    const uint64_t* young_base = nullptr;
    uint8_t* const* card_table = nullptr;
    void* const* heaps = nullptr;
    void* (*enter_heap)(void* scope, int32_t heap) = nullptr;
    void (*leave_heap)(void* scope) = nullptr;
    void* (*new_array)(uint32_t length, uint32_t capacity, void* element_class) = nullptr;
    void (*new_object)(void* out, void* object_class) = nullptr;
    void (*lock_heap)() = nullptr;
    void (*unlock_heap)() = nullptr;
};

bool text_messages_from_located(const LocatorResult& located, TextMessagesHook& out);

bool resolve_text_messages(const TextMessagesHook& hook, uint64_t image_base, uint32_t image_size,
                           TextMessagesGame& out) noexcept;

struct TextMessagesNative {
    TextMessagesGame game{};
    bool (*thread_ready)() noexcept = nullptr;
    std::size_t (*readable_from)(uint64_t address, std::size_t max) noexcept = nullptr;
    void (*on_fault)(const char* step, const void* target, const FaultReport& report) noexcept =
        nullptr;
    std::atomic<bool> disabled{false};
    std::mutex mutex;  
};

vise_status_t text_message_add_native(void* user, NativeCallContext& ctx) noexcept;

}  
