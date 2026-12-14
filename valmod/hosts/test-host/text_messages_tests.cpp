
#include <vise/text_messages.hpp>

#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <functional>
#include <iterator>
#include <string>
#include <vector>

namespace {

using namespace vise::core;
namespace sh = vise::core::script_heap;
namespace tm = vise::core::text_message_tables;
namespace sv = vise::core::text_message_save;
namespace ts = vise::core::text_message_state;
namespace tp = vise::core::text_message_phones;

#define CHECK(...)                                                                \
    do {                                                                          \
        if (!(__VA_ARGS__)) {                                                     \
            std::fprintf(stderr, "%s:%d: %s\n", __func__, __LINE__, #__VA_ARGS__); \
            return false;                                                         \
        }                                                                         \
    } while (false)

inline void* at_address(uint64_t address)
{
    if (address == 0u)
        std::abort();
    return reinterpret_cast<void*>(static_cast<uintptr_t>(address));
}

template <class T>
T get(uint64_t address)
{
    T value{};
    std::memcpy(&value, at_address(address), sizeof(value));
    return value;
}

template <class T>
void put(uint64_t address, T value)
{
    std::memcpy(at_address(address), &value, sizeof(value));
}

struct FakeClass {
    uint64_t unused[2] = {};
    uint64_t type_id = 0;
};

const FakeClass entries_class{{}, text_message_entries_type};
const FakeClass list_class{{}, text_message_list_type};
const FakeClass items_class{{}, text_message_items_type};
const FakeClass save_class{{}, text_message_save_type};
const FakeClass save_owner_class{{}, text_message_save_owner_type};
const FakeClass other_class{{}, 0x1111111111111111ull};
const FakeClass lists_class{{}, text_message_lists_type};
const FakeClass states_class{{}, text_message_states_type};
const FakeClass state_entries_class{{}, text_message_state_entries_type};
const FakeClass state_class{{}, text_message_state_type};
const FakeClass head_class{{}, text_message_state_head_type};
const FakeClass hash_list_class{{}, text_message_hash_list_type};
const FakeClass hash_items_class{{}, text_message_hash_items_type};
const FakeClass order_class{{}, text_message_order_type};
const FakeClass bucket_class{{}, 0x1153C3E0CBD08DC9ull};
const FakeClass model_class{{}, text_message_model_type};
const FakeClass phones_class{{}, text_message_phones_type};
const FakeClass phone_entries_class{{}, text_message_phone_entries_type};
const FakeClass character_phones_class{{}, text_message_character_phones_type};
const FakeClass character_entries_class{{}, text_message_character_phone_entries_type};

const int fake_array_type = 0;

uint64_t address_of(const void* object)
{
    return static_cast<uint64_t>(reinterpret_cast<uintptr_t>(object));
}

constexpr uint64_t heap_bytes = 0x400000u;   
constexpr uint64_t young_bytes = 0x200000u;
constexpr uint64_t block_header = 0x40u;
constexpr std::size_t heap_object_bytes = 0x3990u;
constexpr uint32_t dictionary_capacity = 7u;
constexpr uint32_t table_groups = 4u;
constexpr int32_t data_version = 4150;
constexpr uint32_t save_slots = 32u;  
constexpr uint32_t thread_room = 8u;  
constexpr int32_t lucia_first = 10;   
constexpr int32_t lucia_slots = 6;
constexpr int32_t cal_first = 16;  
constexpr int32_t cal_slots = 2;
constexpr int32_t unstarted_first = 18;
constexpr int32_t unstarted_slots = 2;
constexpr int32_t quiet_first = 24;
constexpr int32_t quiet_slots = 1;
constexpr uint32_t order_capacity = 4u;  

constexpr uint32_t lucia = 0xB5A11D21u;
constexpr uint32_t cal = 0x0CA10001u;
constexpr uint32_t unstarted = 0x0BADF00Du;  
constexpr uint32_t quiet = 0x0BADF013u;      
constexpr uint32_t m1 = 0x10000001u;
constexpr uint32_t m2 = 0x10000002u;
constexpr uint32_t m3 = 0x10000003u;
constexpr uint32_t m4 = 0x10000004u;  
constexpr uint32_t m5 = 0x10000005u;  
constexpr uint32_t c1 = 0x20000001u;
constexpr uint32_t c2 = 0x20000002u;  
constexpr uint32_t u1 = 0x30000001u;  
constexpr uint32_t u2 = 0x30000002u;  
constexpr uint32_t q1 = 0x31000001u;  

constexpr uint32_t hero = 0x072B3FF4u;
constexpr uint32_t heroine = 0xD058819Fu;
constexpr uint32_t extra = 0x0C5B75FBu;   
constexpr uint32_t sender = 0xFA54B22Fu;  
constexpr uint32_t hero_phone = 0x87435872u;
constexpr uint32_t heroine_phone = 0x1786051Bu;
constexpr uint32_t extra_phone = 0x26A2B782u;
constexpr uint32_t participant_groups = 2u;

enum class Alloc { young, old, null, wrong_length, outside };
enum class Place { large, block, young };

struct Fake {
    std::vector<std::byte> heap_store;
    uint64_t base = 0;
    std::vector<uint8_t> cards;
    uint8_t* card_table = nullptr;
    uint64_t heap_base_value = 0;
    uint64_t young_base_value = 0;
    std::vector<std::byte> heap_objects[sh::heap_count];
    void* heaps[sh::heap_count] = {};
    uint64_t young_next[sh::heap_count] = {};
    uint64_t next_block = 0;
    uint64_t old_next[sh::heap_count] = {};
    uint64_t old_end[sh::heap_count] = {};
    uint64_t entries = 0;  
    uint32_t entry_count = 0;
    uint64_t lists = 0;          
    uint64_t states = 0;         
    uint64_t state_entries = 0;  
    uint64_t order = 0;          
    uint64_t shared = 0;         
    uint64_t model = 0;          
    uint64_t phones = 0;         
    uint64_t phone_entries = 0;  
    uint64_t characters = 0;     
    uint64_t character_entries = 0;
    std::vector<std::byte> participant_groups;  
    std::vector<uint32_t> participant_store;    
    std::size_t participant_next = 0;

    std::vector<std::byte> root;
    void* tables = nullptr;
    std::vector<std::byte> groups;
    std::vector<std::byte> threads;  
    uint64_t save = 0;               
    uint64_t save_owner = 0;         

    std::vector<std::string> calls;
    std::vector<std::string> faults;
    int current_heap = 4;
    bool thread_ok = true;
    uint64_t extent = heap_bytes;
    Alloc alloc = Alloc::young;
    bool fault_in_new_array = false;
    bool fault_in_lock = false;
    int lock_depth = 0;               
    std::vector<uint32_t> at_unlock;  
    std::vector<uint32_t> saved_at_unlock;  
    std::vector<uint8_t> cards_at_unlock;   
    std::function<void()> during_new_array;  
    uint64_t last_array = 0;
    std::vector<std::byte> stray;  
    int allocations = 0;
    std::function<void(int)> during_allocation;
    Alloc object_alloc = Alloc::young;  
    bool fault_in_new_object = false;
    uint64_t last_object = 0;
    std::vector<std::byte> stray_object;
};

Fake g;

uint64_t young_alloc(std::size_t bytes, int heap)
{
    const uint64_t at = g.young_next[heap];
    g.young_next[heap] += (bytes + 15u) & ~std::size_t{15u};
    return at;
}

uint64_t old_alloc(std::size_t bytes, int heap)
{
    bytes = (bytes + 15u) & ~std::size_t{15u};
    if (g.old_next[heap] == 0u || g.old_next[heap] + bytes > g.old_end[heap]) {
        const uint64_t block = g.next_block;
        g.next_block += sh::block_size;
        put<uint64_t>(block + sh::block_owner, address_of(g.heaps[heap]) + sh::block_owner_bias);
        g.old_next[heap] = block + block_header;
        g.old_end[heap] = block + sh::block_size;
    }
    const uint64_t at = g.old_next[heap];
    g.old_next[heap] += bytes;
    return at;
}

uint64_t large_alloc(std::size_t bytes, int heap)
{
    bytes = (bytes + 7u) & ~std::size_t{7u};
    const uint64_t region = g.next_block;
    g.next_block += (0x400u + sh::large_header + bytes + 0xFFFFu) & ~uint64_t{0xFFFFu};
    const uint64_t header = region + 0x400u;
    put<uint64_t>(header + sh::large_size, bytes);
    put<uint64_t>(header + sh::large_owner, address_of(g.heaps[heap]) + sh::large_owner_bias);
    put<uint64_t>(header + sh::large_distance, sh::large_header);
    return header + sh::large_header;
}

uint64_t large_header_of(uint64_t object)
{
    return object - sh::large_header;
}

uint64_t make_array(uint64_t at, const FakeClass& element_class, uint64_t element_size,
                    uint32_t length, uint32_t capacity)
{
    put<uint64_t>(at, address_of(&fake_array_type));
    put<uint32_t>(at + sh::array_length, length);
    put<uint32_t>(at + sh::array_capacity, capacity);
    put<uint64_t>(at + sh::array_element_size, element_size);
    put<uint64_t>(at + sh::array_element_class, address_of(&element_class));
    return at;
}

std::size_t array_bytes(uint64_t element_size, uint32_t capacity)
{
    return static_cast<std::size_t>(sh::array_elements + element_size * capacity);
}

uint64_t make_items(const std::vector<uint32_t>& messages, int heap, bool young)
{
    const auto count = static_cast<uint32_t>(messages.size());
    const std::size_t bytes = array_bytes(4u, count);
    const uint64_t items =
        make_array(young ? young_alloc(bytes, heap) : old_alloc(bytes, heap), items_class, 4u,
                   count, count);
    for (uint32_t i = 0; i < count; ++i)
        put<uint32_t>(items + sh::array_elements + 4u * i, messages[i]);
    return items;
}

uint64_t make_list(const std::vector<uint32_t>& messages, int heap, bool young)
{
    const uint64_t items = make_items(messages, heap, young);
    const uint64_t list = young ? young_alloc(0x20u, heap) : old_alloc(0x20u, heap);
    put<uint64_t>(list, address_of(&list_class));
    put<uint64_t>(list + sh::list_items, items);
    put<uint32_t>(list + sh::list_size, static_cast<uint32_t>(messages.size()));
    return list;
}

uint64_t entry_at(uint64_t entries, uint32_t index)
{
    return entries + sh::array_elements + sh::entry_size * index;
}

void set_entry(uint64_t entries, uint32_t index, uint32_t thread, uint64_t list)
{
    const uint64_t entry = entry_at(entries, index);
    put<int32_t>(entry + sh::entry_hash_code, static_cast<int32_t>(thread & 0x7FFFFFFFu));
    put<int32_t>(entry + sh::entry_hash_code + 4u, -1);
    put<uint32_t>(entry + sh::entry_key, thread);
    put<uint64_t>(entry + sh::entry_value, list);
}

uint64_t make_dictionary()
{
    return make_array(old_alloc(array_bytes(sh::entry_size, dictionary_capacity), 2),
                      entries_class, sh::entry_size, dictionary_capacity, dictionary_capacity);
}

uint64_t make_dictionary_object(const FakeClass& dictionary_class, uint64_t entries)
{
    const uint32_t length = get<uint32_t>(entries + sh::array_length);
    const uint64_t buckets =
        make_array(old_alloc(array_bytes(4u, length), 2), bucket_class, 4u, length, length);
    for (uint32_t i = 0; i < length; ++i)
        put<int32_t>(buckets + sh::array_elements + 4u * i, -1);
    const uint64_t dictionary = old_alloc(sh::dictionary_bytes, 2);
    put<uint64_t>(dictionary, address_of(&dictionary_class));
    put<uint64_t>(dictionary + sh::dictionary_buckets, buckets);
    put<uint64_t>(dictionary + sh::dictionary_entries, entries);
    put<int32_t>(dictionary + sh::dictionary_free_list, -1);
    return dictionary;
}

uint64_t bucket_of(uint64_t dictionary, uint32_t key)
{
    const uint64_t buckets = get<uint64_t>(dictionary + sh::dictionary_buckets);
    const uint32_t length = get<uint32_t>(buckets + sh::array_length);
    return buckets + sh::array_elements + 4u * ((key & 0x7FFFFFFFu) % length);
}

void dictionary_add(uint64_t dictionary, uint32_t key, uint64_t value)
{
    const uint64_t entries = get<uint64_t>(dictionary + sh::dictionary_entries);
    const int32_t index = get<int32_t>(dictionary + sh::dictionary_count);
    const uint64_t bucket = bucket_of(dictionary, key);
    set_entry(entries, static_cast<uint32_t>(index), key, value);
    put<int32_t>(entry_at(entries, static_cast<uint32_t>(index)) + sh::entry_next,
                 get<int32_t>(bucket));
    put<int32_t>(bucket, index);
    put<int32_t>(dictionary + sh::dictionary_count, index + 1);
    put<int32_t>(dictionary + sh::dictionary_version,
                 get<int32_t>(dictionary + sh::dictionary_version) + 1);
}

uint64_t dictionary_find(uint64_t dictionary, uint32_t key)
{
    const uint64_t buckets = get<uint64_t>(dictionary + sh::dictionary_buckets);
    if (buckets == 0u || get<uint64_t>(buckets) != address_of(&fake_array_type) ||
        get<uint32_t>(buckets + sh::array_length) == 0u)
        return 0u;
    const uint64_t entries = get<uint64_t>(dictionary + sh::dictionary_entries);
    const auto hash_code = static_cast<int32_t>(key & 0x7FFFFFFFu);
    int32_t index = get<int32_t>(bucket_of(dictionary, key));
    for (int steps = 0; index >= 0 && steps < 64; ++steps) {
        const uint64_t entry = entry_at(entries, static_cast<uint32_t>(index));
        if (get<int32_t>(entry + sh::entry_hash_code) == hash_code &&
            get<uint32_t>(entry + sh::entry_key) == key)
            return get<uint64_t>(entry + sh::entry_value);
        index = get<int32_t>(entry + sh::entry_next);
    }
    return 0u;
}

int32_t count_of(uint64_t dictionary)
{
    return get<int32_t>(dictionary + sh::dictionary_count);
}

int32_t version_of(uint64_t dictionary)
{
    return get<int32_t>(dictionary + sh::dictionary_version);
}

uint64_t small_entry_at(uint64_t entries, uint32_t index)
{
    return entries + sh::array_elements + sh::small_entry_size * index;
}

void small_add(uint64_t dictionary, uint32_t key, uint32_t value)
{
    const uint64_t entries = get<uint64_t>(dictionary + sh::dictionary_entries);
    const int32_t index = count_of(dictionary);
    const uint64_t bucket = bucket_of(dictionary, key);
    const uint64_t entry = small_entry_at(entries, static_cast<uint32_t>(index));
    put<int32_t>(entry + sh::entry_hash_code, static_cast<int32_t>(key & 0x7FFFFFFFu));
    put<int32_t>(entry + sh::entry_next, get<int32_t>(bucket));
    put<uint32_t>(entry + sh::entry_key, key);
    put<uint32_t>(entry + sh::small_entry_value, value);
    put<int32_t>(bucket, index);
    put<int32_t>(dictionary + sh::dictionary_count, index + 1);
    put<int32_t>(dictionary + sh::dictionary_version, version_of(dictionary) + 1);
}

uint64_t make_phone_list(const std::vector<uint32_t>& threads, uint32_t capacity, int heap = 2)
{
    const uint64_t items =
        make_array(old_alloc(array_bytes(ts::hash_bytes, capacity), heap), hash_items_class,
                   ts::hash_bytes, capacity, capacity);
    for (std::size_t i = 0; i < threads.size(); ++i)
        put<uint32_t>(items + sh::array_elements + ts::hash_bytes * i, threads[i]);
    const uint64_t list = old_alloc(ts::hash_list_bytes, heap);
    put<uint64_t>(list, address_of(&hash_list_class));
    put<uint64_t>(list + sh::list_items, items);
    put<uint32_t>(list + sh::list_size, static_cast<uint32_t>(threads.size()));
    put<uint32_t>(list + sh::list_version, static_cast<uint32_t>(threads.size()));
    return list;
}

uint64_t phone_list(uint32_t phone)
{
    return dictionary_find(g.phones, phone);
}

void set_phone_list(uint32_t phone, uint64_t list)
{
    for (int32_t i = 0; i < count_of(g.phones); ++i) {
        const uint64_t entry = entry_at(g.phone_entries, static_cast<uint32_t>(i));
        if (get<uint32_t>(entry + sh::entry_key) == phone)
            put<uint64_t>(entry + sh::entry_value, list);
    }
}

uint64_t make_hash_list(int heap)
{
    const uint64_t items =
        make_array(old_alloc(array_bytes(ts::hash_bytes, 0u), heap), hash_items_class,
                   ts::hash_bytes, 0u, 0u);
    const uint64_t list = old_alloc(ts::hash_list_bytes, heap);
    put<uint64_t>(list, address_of(&hash_list_class));
    put<uint64_t>(list + ts::hash_list_items, items);
    return list;
}

uint64_t make_state(int heap)
{
    const uint64_t head = old_alloc(ts::head_bytes, heap);
    put<uint64_t>(head, address_of(&head_class));
    put<uint32_t>(head + ts::head_index, 0xFFFFFFFFu);
    put<uint64_t>(head + ts::head_shared, g.shared);
    const uint64_t state = old_alloc(ts::bytes, heap);
    put<uint64_t>(state, address_of(&state_class));
    put<uint64_t>(state + ts::head, head);
    put<uint64_t>(state + ts::first_list, make_hash_list(heap));
    put<uint64_t>(state + ts::second_list, make_hash_list(heap));
    return state;
}

bool state_as_loaded(uint64_t state)
{
    if (state == 0u || get<uint64_t>(state) != address_of(&state_class))
        return false;
    const uint64_t head = get<uint64_t>(state + ts::head);
    if (get<uint64_t>(head) != address_of(&head_class) || get<uint64_t>(head + 0x08u) != 0u ||
        get<uint64_t>(head + ts::head_index) != 0xFFFFFFFFull ||
        get<uint64_t>(head + ts::head_shared) != g.shared || get<uint64_t>(head + 0x20u) != 0u ||
        get<uint64_t>(head + 0x28u) != 0u)
        return false;
    const uint64_t first = get<uint64_t>(state + ts::first_list);
    const uint64_t second = get<uint64_t>(state + ts::second_list);
    for (const uint64_t list : {first, second}) {
        if (get<uint64_t>(list) != address_of(&hash_list_class) ||
            get<uint64_t>(list + 0x10u) != 0u || get<uint64_t>(list + 0x18u) != 0u)
            return false;
        const uint64_t items = get<uint64_t>(list + ts::hash_list_items);
        if (get<uint64_t>(items) != address_of(&fake_array_type) ||
            get<uint32_t>(items + sh::array_length) != 0u ||
            get<uint64_t>(items + sh::array_element_size) != ts::hash_bytes ||
            get<uint64_t>(items + sh::array_element_class) != address_of(&hash_items_class))
            return false;
    }
    return first != second &&
           get<uint64_t>(first + ts::hash_list_items) != get<uint64_t>(second + ts::hash_list_items);
}

uint64_t add_thread(uint32_t thread, const std::vector<uint32_t>& messages, int heap = 2,
                    bool young = false)
{
    const uint64_t list = make_list(messages, heap, young);
    dictionary_add(g.lists, thread, list);
    g.entry_count = static_cast<uint32_t>(count_of(g.lists));
    dictionary_add(g.states, thread, make_state(heap));
    return list;
}

uint64_t list_of(uint32_t thread)
{
    for (uint32_t i = 0; i < dictionary_capacity; ++i) {
        const uint64_t entry = entry_at(g.entries, i);
        if (get<uint32_t>(entry + sh::entry_key) == thread &&
            get<int32_t>(entry + sh::entry_hash_code) >= 0)
            return get<uint64_t>(entry + sh::entry_value);
    }
    return 0u;
}

std::vector<uint32_t> messages_in(uint64_t list)
{
    std::vector<uint32_t> out;
    if (list == 0u)
        return out;
    const uint64_t items = get<uint64_t>(list + sh::list_items);
    const uint32_t size = get<uint32_t>(list + sh::list_size);
    for (uint32_t i = 0; i < size; ++i)
        out.push_back(get<uint32_t>(items + sh::array_elements + 4u * i));
    return out;
}

std::vector<uint32_t> messages_of(uint32_t thread)
{
    return messages_in(list_of(thread));
}

std::vector<uint32_t> threads_on(uint32_t phone)
{
    return messages_in(phone_list(phone));
}

void set_participants(uint32_t thread, const std::vector<uint32_t>& characters)
{
    const uint64_t data = address_of(g.participant_groups.data());
    const auto slot_of = [&](uint32_t group, std::size_t slot) {
        return data + uint64_t{group} * tm::participant_group_size + tm::slots_per_group +
               slot * tm::participant_slot_size;
    };
    uint64_t record = 0u;
    for (uint32_t group = 0; group < participant_groups; ++group) {
        for (std::size_t slot = 0; slot < tm::slots_per_group; ++slot) {
            const uint64_t control = data + uint64_t{group} * tm::participant_group_size + slot;
            if ((get<uint8_t>(control) & 0x80u) == 0u && get<uint32_t>(slot_of(group, slot)) == thread)
                record = slot_of(group, slot);
        }
    }
    for (uint32_t probe = 0; probe < participant_groups && record == 0u; ++probe) {
        const uint32_t group = ((thread >> 7) + probe) & (participant_groups - 1u);
        for (std::size_t slot = 0; slot < tm::slots_per_group && record == 0u; ++slot) {
            const uint64_t control = data + uint64_t{group} * tm::participant_group_size + slot;
            if ((get<uint8_t>(control) & 0x80u) == 0u)
                continue;
            put<uint8_t>(control, static_cast<uint8_t>(thread & 0x7Fu));
            record = slot_of(group, slot);
            put<uint32_t>(record, thread);
        }
    }
    const uint64_t items = address_of(g.participant_store.data() + g.participant_next);
    for (const uint32_t character : characters)
        g.participant_store[g.participant_next++] = character;
    put<uint32_t>(record + 8u, static_cast<uint32_t>(characters.size()));
    put<uint32_t>(record + tm::participant_count, static_cast<uint32_t>(characters.size()));
    put<uint64_t>(record + tm::participant_items, items);
}

void add_message(uint32_t message, uint32_t thread)
{
    const uint64_t data = address_of(g.groups.data());
    for (uint32_t probe = 0; probe < table_groups; ++probe) {
        const uint32_t group = ((message >> 7) + probe) & (table_groups - 1u);
        const uint64_t at = data + uint64_t{group} * tm::group_size;
        for (std::size_t slot = 0; slot < tm::slots_per_group; ++slot) {
            if ((get<uint8_t>(at + slot) & 0x80u) == 0u)
                continue;
            put<uint8_t>(at + slot, static_cast<uint8_t>(message & 0x7Fu));
            const uint64_t record = at + tm::slots_per_group + slot * tm::slot_size;
            put<uint32_t>(record, message);
            put<uint32_t>(record + tm::slot_message, message);
            put<uint32_t>(record + tm::slot_thread, thread);
            return;
        }
    }
}

uint64_t slot_at(uint64_t save, int32_t index)
{
    return save + sh::array_elements + sv::slot_size * static_cast<uint64_t>(index);
}

void set_slot(int32_t index, uint32_t message, uint32_t state = text_message_shown_state)
{
    put<uint32_t>(slot_at(g.save, index) + sv::slot_message, message);
    put<uint32_t>(slot_at(g.save, index) + sv::slot_state, state);
}

std::vector<uint32_t> order_of()
{
    std::vector<uint32_t> out;
    const uint64_t order = g.order;
    for (uint32_t i = 0; i < get<uint32_t>(order + sh::array_length); ++i)
        out.push_back(get<uint32_t>(order + sh::array_elements + sv::order_item * i));
    return out;
}

void set_order(const std::vector<uint32_t>& threads)
{
    for (uint32_t i = 0; i < order_capacity; ++i)
        put<uint32_t>(g.order + sh::array_elements + sv::order_item * i,
                      i < threads.size() ? threads[i] : 0u);
}

uint64_t make_save(int heap = 2, Place place = Place::large, uint32_t slots = save_slots)
{
    const std::size_t bytes = array_bytes(sv::slot_size, slots);
    const uint64_t at = place == Place::large   ? large_alloc(bytes, heap)
                        : place == Place::block ? old_alloc(bytes, heap)
                                                : young_alloc(bytes, heap);
    return make_array(at, save_class, sv::slot_size, slots, slots);
}

uint64_t make_save_owner(uint64_t save, int32_t version = data_version)
{
    const uint64_t owner = old_alloc(sv::owner_order_bytes, 2);
    put<uint64_t>(owner, address_of(&save_owner_class));
    put<int32_t>(owner + sv::owner_version, version);
    put<uint64_t>(owner + sv::owner_slots, save);
    put<uint64_t>(owner + sv::owner_order, g.order);
    return owner;
}

uint64_t copy_save(int heap = 2, Place place = Place::large)
{
    const uint64_t copy = make_save(heap, place);
    std::memcpy(at_address(copy + sh::array_elements), at_address(g.save + sh::array_elements),
                sv::slot_size * save_slots);
    return copy;
}

uint64_t move_save(int heap = 2, Place place = Place::large)
{
    const uint64_t moved = copy_save(heap, place);
    put<uint64_t>(g.save_owner + sv::owner_slots, moved);
    g.save = moved;
    return moved;
}

uint64_t thread_record(uint32_t thread)
{
    const uint64_t root = address_of(g.root.data());
    const uint16_t count = get<uint16_t>(root + tm::thread_count);
    for (uint16_t i = 0; i < count; ++i) {
        const uint64_t entry = address_of(g.threads.data()) + uint64_t{i} * tm::thread_entry_size;
        if (get<uint32_t>(entry + tm::thread_key) == thread)
            return entry;
    }
    return 0u;
}

void add_thread_record(uint32_t thread, int32_t first, int32_t count)
{
    const uint64_t root = address_of(g.root.data());
    const uint16_t index = get<uint16_t>(root + tm::thread_count);
    const uint64_t entry = address_of(g.threads.data()) + uint64_t{index} * tm::thread_entry_size;
    put<uint32_t>(entry + tm::thread_key, thread);
    put<uint32_t>(entry + tm::thread_hash, thread);
    put<int32_t>(entry + tm::thread_first_slot, first);
    put<int32_t>(entry + tm::thread_slot_count, count);
    put<uint16_t>(root + tm::thread_count, static_cast<uint16_t>(index + 1u));
}

std::vector<uint32_t> saved_in(uint64_t save, int32_t first, int32_t count)
{
    std::vector<uint32_t> out;
    for (int32_t i = 0; i < count; ++i) {
        const uint32_t message = get<uint32_t>(slot_at(save, first + i) + sv::slot_message);
        if (message == 0u)
            break;
        out.push_back(message);
    }
    return out;
}

std::vector<uint32_t> saved_lucia()
{
    return saved_in(g.save, lucia_first, lucia_slots);
}

std::vector<uint32_t> saved_cal()
{
    return saved_in(g.save, cal_first, cal_slots);
}

int slots_filled(uint64_t save)
{
    int n = 0;
    for (uint32_t i = 0; i < get<uint32_t>(save + sh::array_length); ++i)
        n += get<uint64_t>(slot_at(save, static_cast<int32_t>(i))) != 0u ? 1 : 0;
    return n;
}

int cards_marked()
{
    int n = 0;
    for (const uint8_t card : g.cards)
        n += card != 0u ? 1 : 0;
    return n;
}

uint8_t card_of(uint64_t slot)
{
    return g.cards[static_cast<std::size_t>((slot - g.base) >> sh::card_shift)];
}

uint8_t card_at_unlock(uint64_t slot)
{
    const auto index = static_cast<std::size_t>((slot - g.base) >> sh::card_shift);
    return index < g.cards_at_unlock.size() ? g.cards_at_unlock[index] : uint8_t{0};
}

void* fake_enter_heap(void* scope, int32_t heap)
{
    g.calls.push_back("enter:" + std::to_string(heap));
    const int32_t saved[2] = {g.current_heap, -1};
    std::memcpy(scope, saved, sizeof(saved));
    g.current_heap = heap;
    return scope;
}

void fake_leave_heap(void* scope)
{
    int32_t saved[2] = {};
    std::memcpy(saved, scope, sizeof(saved));
    g.calls.push_back(saved[1] == -1 && g.lock_depth == 0 ? "leave" : "leave?");
    g.current_heap = saved[0];
}

void fake_lock_heap()
{
    g.calls.push_back("lock@" + std::to_string(g.current_heap));
    if (g.fault_in_lock) {
#if defined(_WIN32) && defined(_MSC_VER)
        volatile int* null_ptr = nullptr;
        *null_ptr = 1;
#endif
    }
    ++g.lock_depth;
}

void fake_unlock_heap()
{
    g.calls.push_back("unlock@" + std::to_string(g.current_heap));
    g.at_unlock = messages_of(lucia);
    g.saved_at_unlock = saved_lucia();
    g.cards_at_unlock = g.cards;
    --g.lock_depth;
}

void* fake_new_array(uint32_t length, uint32_t capacity, void* element_class)
{
    std::string call = "new_array:" + std::to_string(length) + "@" + std::to_string(g.current_heap);
    const bool hashes = element_class == &hash_items_class;
    if (capacity != 0u || (element_class != &items_class && !hashes))
        call += "?";
    if (g.lock_depth != 1)
        call += "!";  
    g.calls.push_back(call);
    if (g.fault_in_new_array) {
#if defined(_WIN32) && defined(_MSC_VER)
        volatile int* null_ptr = nullptr;
        *null_ptr = 1;
#endif
    }
    if (g.during_new_array)
        g.during_new_array();
    if (g.during_allocation)
        g.during_allocation(++g.allocations);
    const int heap = g.current_heap >= 0 && g.current_heap < 3 ? g.current_heap : 2;
    const std::size_t bytes = array_bytes(4u, length);
    const FakeClass& made = hashes ? hash_items_class : items_class;
    uint64_t at = 0u;
    switch (g.alloc) {
    case Alloc::null:
        return nullptr;
    case Alloc::young:
        at = make_array(young_alloc(bytes, heap), made, 4u, length, length);
        break;
    case Alloc::old:
        at = make_array(old_alloc(bytes, heap), made, 4u, length, length);
        break;
    case Alloc::wrong_length:
        at = make_array(young_alloc(bytes, heap), made, 4u, length - 1u, length - 1u);
        break;
    case Alloc::outside:
        g.stray.assign(bytes + 16u, std::byte{0});
        at = make_array((address_of(g.stray.data()) + 15u) & ~uint64_t{15u}, made, 4u, length,
                        length);
        break;
    }
    g.last_array = at;
    return reinterpret_cast<void*>(static_cast<uintptr_t>(at));
}

void fake_new_object(void* out, void* object_class)
{
    const auto* made = static_cast<const FakeClass*>(object_class);
    const char* name = made == &list_class        ? "list"
                       : made == &state_class     ? "state"
                       : made == &head_class      ? "head"
                       : made == &hash_list_class ? "hashes"
                                                  : "?";
    std::string call = std::string("new_object:") + name + "@" + std::to_string(g.current_heap);
    if (g.lock_depth != 1)
        call += "!";  
    g.calls.push_back(call);
    if (g.fault_in_new_object) {
#if defined(_WIN32) && defined(_MSC_VER)
        volatile int* null_ptr = nullptr;
        *null_ptr = 1;
#endif
    }
    if (g.during_allocation)
        g.during_allocation(++g.allocations);
    const int heap = g.current_heap >= 0 && g.current_heap < 3 ? g.current_heap : 2;
    const std::size_t bytes = made == &head_class ? ts::head_bytes : std::size_t{0x20u};
    uint64_t at = 0u;
    switch (g.object_alloc) {
    case Alloc::null:
        break;
    case Alloc::young:
    case Alloc::wrong_length:
        at = young_alloc(bytes, heap);
        break;
    case Alloc::old:
        at = old_alloc(bytes, heap);
        break;
    case Alloc::outside:
        g.stray_object.assign(bytes + 16u, std::byte{0});
        at = (address_of(g.stray_object.data()) + 15u) & ~uint64_t{15u};
        break;
    }
    if (at != 0u) {
        std::memset(at_address(at), 0xAB, bytes);
        put<uint64_t>(at, g.object_alloc == Alloc::wrong_length ? address_of(&other_class)
                                                                 : address_of(made));
    }
    g.last_object = at;
    std::memcpy(at_address(address_of(out)), &at, sizeof(at));
}

bool fake_thread_ready() noexcept
{
    return g.thread_ok;
}

std::size_t fake_readable_from(uint64_t address, std::size_t max) noexcept
{
    if (address < g.base || address >= g.base + g.extent)
        return 0u;
    const uint64_t left = g.base + g.extent - address;
    return static_cast<std::size_t>(left < max ? left : max);
}

void fake_on_fault(const char* step, const void*, const FaultReport&) noexcept
{
    g.faults.emplace_back(step);
}

void reset_fake()
{
    g = Fake{};
    g.heap_store.assign(static_cast<std::size_t>(heap_bytes + sh::block_size), std::byte{0});
    g.base = (address_of(g.heap_store.data()) + sh::block_size - 1u) & ~(sh::block_size - 1u);
    g.heap_base_value = g.base;
    g.young_base_value = g.base;
    g.cards.assign(static_cast<std::size_t>(sh::span >> sh::card_shift), uint8_t{0});
    g.card_table = g.cards.data();
    const uint64_t young_begin[sh::heap_count] = {g.base, g.base + 0x80000u, g.base + 0x100000u};
    const uint64_t young_end[sh::heap_count] = {g.base + 0x80000u, g.base + 0x100000u,
                                                g.base + young_bytes};
    for (std::size_t i = 0; i < sh::heap_count; ++i) {
        g.heap_objects[i].assign(heap_object_bytes, std::byte{0});
        g.heaps[i] = g.heap_objects[i].data();
        const uint64_t heap = address_of(g.heaps[i]);
        put<uint64_t>(heap + sh::heap_young_begin, young_begin[i]);
        put<uint64_t>(heap + sh::heap_young_end, young_end[i]);
        put<uint32_t>(heap + sh::heap_index, static_cast<uint32_t>(i));
        g.young_next[i] = young_begin[i];
    }
    g.next_block = g.base + young_bytes;

    g.shared = old_alloc(0x10u, 2);
    put<uint64_t>(g.shared, address_of(&other_class));
    g.entries = make_dictionary();
    g.lists = make_dictionary_object(lists_class, g.entries);
    g.state_entries =
        make_array(old_alloc(array_bytes(sh::entry_size, dictionary_capacity), 2),
                   state_entries_class, sh::entry_size, dictionary_capacity, dictionary_capacity);
    g.states = make_dictionary_object(states_class, g.state_entries);
    add_thread(lucia, {m1, m2, m3});
    add_thread(cal, {c1});

    g.groups.assign(table_groups * tm::group_size, std::byte{0});
    for (uint32_t group = 0; group < table_groups; ++group) {
        for (std::size_t slot = 0; slot < tm::slots_per_group; ++slot)
            put<uint8_t>(address_of(g.groups.data()) + group * tm::group_size + slot, 0x80u);
    }
    g.root.assign(0x100u, std::byte{0});
    put<uint32_t>(address_of(g.root.data()) + tm::groups, table_groups);
    put<uint64_t>(address_of(g.root.data()) + tm::group_data, address_of(g.groups.data()));
    g.tables = g.root.data();
    for (const uint32_t message : {m1, m2, m3, m4, m5})
        add_message(message, lucia);
    add_message(c1, cal);
    add_message(c2, cal);
    add_message(u1, unstarted);
    add_message(u2, unstarted);
    add_message(q1, quiet);

    const uint64_t root = address_of(g.root.data());
    g.threads.assign(thread_room * tm::thread_entry_size, std::byte{0});
    put<int32_t>(root + tm::version, data_version);
    put<int32_t>(root + tm::save_slots, static_cast<int32_t>(save_slots));
    put<uint64_t>(root + tm::thread_data, address_of(g.threads.data()));
    add_thread_record(lucia, lucia_first, lucia_slots);
    add_thread_record(cal, cal_first, cal_slots);
    add_thread_record(unstarted, unstarted_first, unstarted_slots);
    add_thread_record(quiet, quiet_first, quiet_slots);
    g.order = make_array(old_alloc(array_bytes(sv::order_item, order_capacity), 2), order_class,
                         sv::order_item, order_capacity, order_capacity);
    set_order({lucia, cal});
    g.save = make_save();
    g.save_owner = make_save_owner(g.save);
    set_slot(lucia_first, m1);
    set_slot(lucia_first + 1, m2);
    set_slot(lucia_first + 2, m3);
    set_slot(cal_first, c1);

    g.participant_groups.assign(participant_groups * tm::participant_group_size, std::byte{0});
    for (uint32_t group = 0; group < participant_groups; ++group) {
        for (std::size_t slot = 0; slot < tm::slots_per_group; ++slot)
            put<uint8_t>(address_of(g.participant_groups.data()) +
                             group * tm::participant_group_size + slot,
                         0x80u);
    }
    put<uint32_t>(root + tm::participant_groups, participant_groups);
    put<uint64_t>(root + tm::participant_group_data, address_of(g.participant_groups.data()));
    g.participant_store.assign(256u, 0u);
    set_participants(lucia, {hero, 0x3EF528FEu});
    set_participants(cal, {hero, heroine});
    set_participants(unstarted, {hero, sender});
    set_participants(quiet, {heroine, hero});

    g.character_entries =
        make_array(old_alloc(array_bytes(sh::small_entry_size, dictionary_capacity), 2),
                   character_entries_class, sh::small_entry_size, dictionary_capacity,
                   dictionary_capacity);
    g.characters = make_dictionary_object(character_phones_class, g.character_entries);
    small_add(g.characters, hero, hero_phone);
    small_add(g.characters, heroine, heroine_phone);
    small_add(g.characters, extra, extra_phone);
    g.phone_entries =
        make_array(old_alloc(array_bytes(sh::entry_size, dictionary_capacity), 2),
                   phone_entries_class, sh::entry_size, dictionary_capacity, dictionary_capacity);
    g.phones = make_dictionary_object(phones_class, g.phone_entries);
    dictionary_add(g.phones, hero_phone, make_phone_list({lucia, cal}, 4u));
    dictionary_add(g.phones, heroine_phone, make_phone_list({cal}, 1u));
    g.model = old_alloc(0x20u, 2);
    put<uint64_t>(g.model, address_of(&model_class));
    put<uint64_t>(g.model + tp::model_phones, g.phones);
    put<uint64_t>(g.model + tp::model_lists, g.lists);
}

void make_native(TextMessagesNative& native)
{
    native.game.tables = &g.tables;
    native.game.array_type = &fake_array_type;
    native.game.heap_base = &g.heap_base_value;
    native.game.young_base = &g.young_base_value;
    native.game.card_table = &g.card_table;
    native.game.heaps = g.heaps;
    native.game.enter_heap = fake_enter_heap;
    native.game.leave_heap = fake_leave_heap;
    native.game.new_array = fake_new_array;
    native.game.new_object = fake_new_object;
    native.game.lock_heap = fake_lock_heap;
    native.game.unlock_heap = fake_unlock_heap;
    native.thread_ready = fake_thread_ready;
    native.readable_from = fake_readable_from;
    native.on_fault = fake_on_fault;
}

struct Result {
    vise_status_t status = VISE_OK;
    int value = -1;
};

Result add(TextMessagesNative& native, uint32_t message)
{
    NativeCallContext ctx;
    ctx.push_u64(message);
    Result result{text_message_add_native(&native, ctx)};
    if (ctx.return_count > 0u)
        result.value = static_cast<int>(ctx.returns[0]);
    return result;
}

bool added(const Result& result)
{
    return result.status == VISE_OK && result.value == 1;
}

bool refused(const Result& result)
{
    return result.status == VISE_OK && result.value == 0;
}

using Messages = std::vector<uint32_t>;
using Calls = std::vector<std::string>;

bool untouched()
{
    return g.calls.empty() && cards_marked() == 0 && messages_of(lucia) == Messages{m1, m2, m3} &&
           messages_of(cal) == Messages{c1} && saved_lucia() == Messages{m1, m2, m3} &&
           saved_cal() == Messages{c1} && slots_filled(g.save) == 4 && g.current_heap == 4 &&
           g.lock_depth == 0 && threads_on(hero_phone) == Messages{lucia, cal} &&
           threads_on(heroine_phone) == Messages{cal};
}

bool test_add_appends_in_a_new_array()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const uint64_t list = list_of(lucia);
    const uint64_t old_items = get<uint64_t>(list + sh::list_items);

    CHECK(added(add(native, m4)));
    CHECK(messages_of(lucia) == Messages{m1, m2, m3, m4});
    CHECK(messages_of(cal) == Messages{c1});
    CHECK(list_of(lucia) == list);

    CHECK(g.calls == Calls{"enter:2", "lock@2", "new_array:4@2", "unlock@2", "leave"});
    CHECK(g.at_unlock == Messages{m1, m2, m3, m4});
    CHECK(g.lock_depth == 0);
    CHECK(g.current_heap == 4);
    const uint64_t items = get<uint64_t>(list + sh::list_items);
    CHECK(items == g.last_array);
    CHECK(items != old_items);
    CHECK(get<uint32_t>(items + sh::array_length) == 4u);
    CHECK(get<uint32_t>(items + sh::array_capacity) == 4u);
    CHECK(get<uint32_t>(list + sh::list_size) == 4u);

    CHECK(saved_lucia() == Messages{m1, m2, m3, m4});
    CHECK(get<uint32_t>(slot_at(g.save, lucia_first + 3) + sv::slot_state) ==
          text_message_shown_state);
    CHECK(g.saved_at_unlock == Messages{m1, m2, m3, m4});
    CHECK(saved_cal() == Messages{c1});
    CHECK(slots_filled(g.save) == 5);

    CHECK(get<uint32_t>(old_items + sh::array_length) == 3u);
    CHECK(get<uint32_t>(old_items + sh::array_elements + 8u) == m3);

    CHECK(card_of(list + sh::list_items) == 1u);
    CHECK(card_at_unlock(list + sh::list_items) == 1u);
    CHECK(cards_marked() == 1);
    CHECK(g.faults.empty());
    return true;
}

bool test_add_twice_grows_twice()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    CHECK(added(add(native, m4)));
    CHECK(added(add(native, m5)));
    CHECK(added(add(native, c2)));
    CHECK(messages_of(lucia) == Messages{m1, m2, m3, m4, m5});
    CHECK(messages_of(cal) == Messages{c1, c2});
    CHECK(saved_lucia() == Messages{m1, m2, m3, m4, m5});
    CHECK(saved_cal() == Messages{c1, c2});
    CHECK(slots_filled(g.save) == 7);
    CHECK(g.calls == Calls{"enter:2", "lock@2", "new_array:4@2", "unlock@2", "leave",
                           "enter:2", "lock@2", "new_array:5@2", "unlock@2", "leave",
                           "enter:2", "lock@2", "new_array:2@2", "unlock@2", "leave"});
    return true;
}

bool test_message_past_a_full_group_is_found()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const uint32_t home = (m4 >> 7) & (table_groups - 1u);
    uint32_t late = 0u;
    for (uint32_t i = 1; late == 0u; ++i) {
        const uint32_t message = 0x40000000u + (i << 7);
        if (((message >> 7) & (table_groups - 1u)) != home)
            continue;
        const uint64_t group = address_of(g.groups.data()) + uint64_t{home} * tm::group_size;
        bool full = true;
        for (std::size_t slot = 0; slot < tm::slots_per_group; ++slot)
            full = full && (get<uint8_t>(group + slot) & 0x80u) == 0u;
        add_message(message, lucia);
        if (full)
            late = message;
    }
    CHECK(added(add(native, late)));
    CHECK(messages_of(lucia) == Messages{m1, m2, m3, late});
    return true;
}

bool test_unknown_message_refused()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    CHECK(refused(add(native, 0xDEADBEEFu)));
    CHECK(refused(add(native, 0u)));
    CHECK(untouched());
    return true;
}

struct Started {
    int32_t lists = 0;
    int32_t lists_version = 0;
    int32_t states = 0;
    int32_t states_version = 0;
    std::vector<uint32_t> order;
    uint64_t first_slot = 0;
    int slots = 0;
    std::vector<uint32_t> hero_threads;  
    std::vector<uint32_t> heroine_threads;

    static Started now()
    {
        return Started{count_of(g.lists),
                       version_of(g.lists),
                       count_of(g.states),
                       version_of(g.states),
                       order_of(),
                       get<uint64_t>(slot_at(g.save, unstarted_first)),
                       slots_filled(g.save),
                       threads_on(hero_phone),
                       threads_on(heroine_phone)};
    }
    bool operator==(const Started& other) const
    {
        return lists == other.lists && lists_version == other.lists_version &&
               states == other.states && states_version == other.states_version &&
               order == other.order && first_slot == other.first_slot && slots == other.slots &&
               hero_threads == other.hero_threads && heroine_threads == other.heroine_threads;
    }
};

bool not_started(const Started& before)
{
    return dictionary_find(g.lists, unstarted) == 0u && list_of(unstarted) == 0u &&
           dictionary_find(g.states, unstarted) == 0u && Started::now() == before;
}

bool gave_back()
{
    const std::size_t n = g.calls.size();
    return n >= 2u && g.calls[n - 2u] == "unlock@2" && g.calls[n - 1u] == "leave" &&
           g.current_heap == 4 && g.lock_depth == 0;
}

const Calls start_calls{"enter:2",           "lock@2",
                        "new_object:list@2", "new_array:1@2",
                        "new_object:state@2", "new_object:head@2",
                        "new_object:hashes@2", "new_array:0@2",
                        "new_object:hashes@2", "new_array:0@2",
                        "unlock@2",          "leave"};

bool test_unstarted_thread_is_started()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const Started before = Started::now();

    CHECK(added(add(native, u1)));
    CHECK(g.calls == start_calls);
    CHECK(g.current_heap == 4 && g.lock_depth == 0 && g.faults.empty());

    const uint64_t list = dictionary_find(g.lists, unstarted);
    CHECK(list != 0u && list == list_of(unstarted));
    CHECK(get<uint64_t>(list) == address_of(&list_class));
    CHECK(messages_in(list) == Messages{u1});
    CHECK(get<uint32_t>(list + sh::list_version) == 0u && get<uint64_t>(list + 0x18u) == 0u);
    const uint64_t items = get<uint64_t>(list + sh::list_items);
    CHECK(get<uint32_t>(items + sh::array_length) == 1u);
    CHECK(get<uint64_t>(items + sh::array_element_class) == address_of(&items_class));
    CHECK(state_as_loaded(dictionary_find(g.states, unstarted)));
    CHECK(count_of(g.lists) == before.lists + 1 && version_of(g.lists) == before.lists_version + 1);
    CHECK(count_of(g.states) == before.states + 1 &&
          version_of(g.states) == before.states_version + 1);
    CHECK(dictionary_find(g.lists, lucia) == list_of(lucia) && dictionary_find(g.lists, cal) != 0u);
    CHECK(messages_of(lucia) == Messages{m1, m2, m3} && messages_of(cal) == Messages{c1});
    CHECK(dictionary_find(g.states, lucia) != 0u && dictionary_find(g.states, cal) != 0u);

    CHECK(saved_in(g.save, unstarted_first, unstarted_slots) == Messages{u1});
    CHECK(get<uint32_t>(slot_at(g.save, unstarted_first) + sv::slot_state) ==
          text_message_shown_state);
    CHECK(slots_filled(g.save) == before.slots + 1);
    CHECK(order_of() == Messages{unstarted, lucia, cal, 0u});
    CHECK(card_at_unlock(entry_at(g.entries, 2u) + sh::entry_value) == 1u);
    CHECK(card_at_unlock(entry_at(g.state_entries, 2u) + sh::entry_value) == 1u);

    g.calls.clear();
    CHECK(added(add(native, u2)));
    CHECK(g.calls == Calls{"enter:2", "lock@2", "new_array:2@2", "unlock@2", "leave"});
    CHECK(messages_of(unstarted) == Messages{u1, u2});
    CHECK(saved_in(g.save, unstarted_first, unstarted_slots) == Messages{u1, u2});
    CHECK(refused(add(native, u1)));

    CHECK(added(add(native, q1)));
    CHECK(messages_in(dictionary_find(g.lists, quiet)) == Messages{q1});
    CHECK(state_as_loaded(dictionary_find(g.states, quiet)));
    CHECK(dictionary_find(g.lists, lucia) == list_of(lucia) &&
          messages_in(dictionary_find(g.lists, cal)) == Messages{c1});
    CHECK(order_of() == Messages{quiet, unstarted, lucia, cal});
    CHECK(saved_in(g.save, quiet_first, quiet_slots) == Messages{q1});
    CHECK(g.faults.empty() && !native.disabled.load());
    return true;
}

bool test_started_thread_is_first_on_its_phones()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const uint64_t hero_list = phone_list(hero_phone);
    const uint64_t heroine_list = phone_list(heroine_phone);
    const uint64_t hero_items = get<uint64_t>(hero_list + sh::list_items);
    const uint64_t heroine_items = get<uint64_t>(heroine_list + sh::list_items);

    CHECK(added(add(native, u1)));
    CHECK(g.calls == start_calls);
    CHECK(threads_on(hero_phone) == Messages{unstarted, lucia, cal});
    CHECK(get<uint64_t>(hero_list + sh::list_items) == hero_items);
    CHECK(get<uint32_t>(hero_list + sh::list_version) == 3u);
    CHECK(threads_on(heroine_phone) == Messages{cal});

    g.calls.clear();
    CHECK(added(add(native, q1)));
    CHECK(g.calls.size() == start_calls.size() + 1u);
    CHECK(g.calls[g.calls.size() - 3u] == "new_array:2@2");
    CHECK(threads_on(hero_phone) == Messages{quiet, unstarted, lucia, cal});
    CHECK(threads_on(heroine_phone) == Messages{quiet, cal});
    const uint64_t grown = get<uint64_t>(heroine_list + sh::list_items);
    CHECK(grown != heroine_items && get<uint32_t>(grown + sh::array_length) == 2u);
    CHECK(get<uint64_t>(grown + sh::array_element_class) == address_of(&hash_items_class));
    CHECK(get<uint32_t>(heroine_items + sh::array_elements) == cal);
    CHECK(get<uint32_t>(heroine_list + sh::list_version) == 2u);
    CHECK(card_at_unlock(heroine_list + sh::list_items) == 1u);
    CHECK(g.faults.empty() && !native.disabled.load());
    return true;
}

bool test_start_refused_without_its_phones()
{
    const auto refuses = [](const std::function<void()>& damage) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        damage();
        const Started before = Started::now();
        const Result result = add(native, u1);
        return refused(result) && g.calls.empty() && cards_marked() == 0 && g.faults.empty() &&
               !native.disabled.load() && not_started(before);
    };
    CHECK(refuses([] { set_participants(unstarted, {}); }));
    CHECK(refuses([] { set_participants(unstarted, {sender}); }));
    CHECK(refuses([] { set_participants(unstarted, {sender, hero, heroine, extra, 1u, 2u, 3u, 4u, 5u}); }));
    CHECK(refuses([] { set_participants(unstarted, {hero, extra}); }));
    CHECK(refuses([] {
        const uint64_t list = phone_list(hero_phone);
        put<uint32_t>(get<uint64_t>(list + sh::list_items) + sh::array_elements + 8u, unstarted);
        put<uint32_t>(list + sh::list_size, 3u);
    }));
    CHECK(refuses([] {
        put<uint64_t>(g.character_entries + sh::array_element_class, address_of(&other_class));
    }));
    CHECK(refuses([] {
        make_array(old_alloc(array_bytes(sh::small_entry_size, 3u), 2), character_entries_class,
                   sh::small_entry_size, 3u, 3u);
    }));
    CHECK(refuses([] { put<uint64_t>(g.characters, address_of(&other_class)); }));
    CHECK(refuses([] { put<uint64_t>(g.model, address_of(&other_class)); }));
    CHECK(refuses([] { put<uint64_t>(g.phones, address_of(&other_class)); }));
    CHECK(refuses([] {
        put<uint64_t>(g.phone_entries + sh::array_element_class, address_of(&other_class));
    }));
    CHECK(refuses([] { put<uint64_t>(phone_list(hero_phone), address_of(&other_class)); }));
    CHECK(refuses([] { put<uint32_t>(phone_list(hero_phone) + sh::list_size, 5u); }));
    CHECK(refuses([] {
        const uint64_t items = get<uint64_t>(phone_list(hero_phone) + sh::list_items);
        put<uint64_t>(items + sh::array_element_class, address_of(&other_class));
    }));
    CHECK(refuses([] { set_phone_list(hero_phone, make_phone_list({lucia, cal}, 4u, 1)); }));

    const auto quiet_refused = [](const std::function<void()>& damage) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        damage();
        const Started before = Started::now();
        const Result result = add(native, q1);
        return refused(result) && g.calls.empty() && cards_marked() == 0 && g.faults.empty() &&
               !native.disabled.load() && dictionary_find(g.lists, quiet) == 0u &&
               dictionary_find(g.states, quiet) == 0u && Started::now() == before;
    };
    CHECK(quiet_refused([] {
        const uint64_t list = make_phone_list({}, 1u);
        put<uint64_t>(list + sh::list_items, get<uint64_t>(phone_list(hero_phone) + sh::list_items));
        put<uint32_t>(list + sh::list_size, 2u);
        set_phone_list(heroine_phone, list);
    }));
    CHECK(threads_on(hero_phone) == Messages{lucia, cal});
    CHECK(quiet_refused([] { set_phone_list(heroine_phone, phone_list(hero_phone)); }));
    return true;
}

bool test_old_objects_mark_no_card()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    g.alloc = Alloc::old;
    g.object_alloc = Alloc::old;
    CHECK(added(add(native, u1)));
    CHECK(messages_of(unstarted) == Messages{u1});
    CHECK(state_as_loaded(dictionary_find(g.states, unstarted)));
    CHECK(cards_marked() == 0);
    return true;
}

bool test_start_refused_when_not_as_expected()
{
    const auto refuses = [](const std::function<void()>& damage) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        damage();
        const Started before = Started::now();
        const Result result = add(native, u1);
        return refused(result) && g.calls.empty() && cards_marked() == 0 && g.faults.empty() &&
               !native.disabled.load() && not_started(before);
    };
    const auto template_state = [] { return dictionary_find(g.states, lucia); };

    CHECK(refuses([] { set_order({lucia, unstarted, cal}); }));
    CHECK(refuses([] { set_order({lucia, cal, 0x0A0A0A0Au, 0x0B0B0B0Bu}); }));
    CHECK(refuses([] { set_slot(unstarted_first, 0u, 1u); }));
    CHECK(refuses([] { set_slot(unstarted_first + 1, u2); }));
    {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        const uint64_t state = make_state(2);
        dictionary_add(g.states, unstarted, state);
        const Started before = Started::now();
        CHECK(refused(add(native, u1)));
        CHECK(g.calls.empty() && cards_marked() == 0 && g.faults.empty());
        CHECK(list_of(unstarted) == 0u && dictionary_find(g.states, unstarted) == state);
        CHECK(Started::now() == before);
    }
    CHECK(refuses([] { put<int32_t>(g.lists + sh::dictionary_count, 7); }));
    CHECK(refuses([] { put<int32_t>(g.states + sh::dictionary_count, 7); }));
    CHECK(refuses([] { put<int32_t>(g.lists + sh::dictionary_free_count, 1); }));
    CHECK(refuses([] { put<int32_t>(g.states + sh::dictionary_free_list, 0); }));
    CHECK(refuses([] {
        put<uint32_t>(get<uint64_t>(g.lists + sh::dictionary_buckets) + sh::array_length, 5u);
    }));
    CHECK(refuses([] { put<uint64_t>(g.states + sh::dictionary_buckets, uint64_t{0}); }));
    CHECK(refuses([] {
        put<int32_t>(bucket_of(g.lists, unstarted), get<int32_t>(g.lists + sh::dictionary_count));
    }));
    CHECK(refuses([] { put<int32_t>(bucket_of(g.states, unstarted), -2); }));
    CHECK(refuses([] {
        put<int32_t>(bucket_of(g.states, unstarted), 0);
        put<int32_t>(entry_at(g.state_entries, 0u) + sh::entry_next, 0);
    }));
    CHECK(refuses([] {
        put<uint64_t>(g.state_entries + sh::array_element_class, address_of(&other_class));
    }));
    CHECK(refuses([] {
        make_array(old_alloc(array_bytes(sh::entry_size, 3u), 2), state_entries_class,
                   sh::entry_size, 3u, 3u);
    }));
    CHECK(refuses([] { put<uint64_t>(g.states, address_of(&other_class)); }));
    CHECK(refuses([] { put<uint64_t>(g.lists, address_of(&other_class)); }));
    CHECK(refuses([] { put<int32_t>(g.states + sh::dictionary_count, 0); }));
    CHECK(refuses([&] {
        put<uint64_t>(get<uint64_t>(template_state() + ts::head), address_of(&other_class));
    }));
    CHECK(refuses([&] {
        put<uint64_t>(get<uint64_t>(template_state() + ts::first_list), address_of(&other_class));
    }));
    CHECK(refuses([&] {
        const uint64_t list = get<uint64_t>(template_state() + ts::second_list);
        put<uint64_t>(get<uint64_t>(list + ts::hash_list_items) + sh::array_element_class,
                      address_of(&other_class));
    }));
    CHECK(refuses([&] { put<uint64_t>(template_state(), address_of(&other_class)); }));
    CHECK(refuses([] { put<uint64_t>(g.save_owner + sv::owner_order, uint64_t{0}); }));
    CHECK(refuses([] { put<uint64_t>(g.order + sh::array_element_class, address_of(&other_class)); }));
    CHECK(refuses([] {
        const uint64_t moved =
            make_array(old_alloc(array_bytes(sv::order_item, order_capacity), 1), order_class,
                       sv::order_item, order_capacity, order_capacity);
        std::memcpy(at_address(moved + sh::array_elements), at_address(g.order + sh::array_elements),
                    sv::order_item * order_capacity);
        put<uint64_t>(g.save_owner + sv::owner_order, moved);
        g.order = moved;
    }));
    CHECK(refuses([] { move_save(1); }));
    return true;
}

bool test_start_finds_everything_again()
{
    const auto starts = [](int at, const std::function<void()>& move) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        g.during_allocation = [at, move](int n) {
            if (n == at)
                move();
        };
        return added(add(native, u1)) && g.calls == start_calls &&
               messages_of(unstarted) == Messages{u1} &&
               state_as_loaded(dictionary_find(g.states, unstarted)) &&
               saved_in(g.save, unstarted_first, unstarted_slots) == Messages{u1} &&
               order_of() == Messages{unstarted, lucia, cal, 0u} && messages_of(lucia) == Messages{m1, m2, m3} &&
               g.faults.empty();
    };
    const auto waiting = [](uint64_t entries) {
        return entry_at(entries, 2u) + sh::entry_value;
    };

    uint64_t stale_list = 0u;
    CHECK(starts(2, [&] {
        stale_list = get<uint64_t>(waiting(g.entries));
        const uint64_t moved = old_alloc(0x20u, 2);
        std::memcpy(at_address(moved), at_address(stale_list), 0x20u);
        put<uint64_t>(waiting(g.entries), moved);
    }));
    CHECK(stale_list != 0u && list_of(unstarted) != stale_list);
    CHECK(get<uint64_t>(stale_list + sh::list_items) == 0u);
    CHECK(get<uint32_t>(stale_list + sh::list_size) == 0u);

    uint64_t stale_state = 0u;
    CHECK(starts(5, [&] {
        stale_state = get<uint64_t>(waiting(g.state_entries));
        const uint64_t moved = old_alloc(ts::bytes, 2);
        std::memcpy(at_address(moved), at_address(stale_state), ts::bytes);
        put<uint64_t>(waiting(g.state_entries), moved);
    }));
    CHECK(stale_state != 0u && dictionary_find(g.states, unstarted) != stale_state);
    CHECK(get<uint64_t>(stale_state + ts::head) != 0u);
    CHECK(get<uint64_t>(stale_state + ts::first_list) == 0u);

    for (const int at : {3, 8}) {
        uint64_t stale_entries = 0u;
        CHECK(starts(at, [&] {
            stale_entries = g.entries;
            const std::size_t bytes = array_bytes(sh::entry_size, dictionary_capacity);
            const uint64_t moved = old_alloc(bytes, 2);
            std::memcpy(at_address(moved), at_address(stale_entries), bytes);
            std::memset(at_address(stale_entries), 0, bytes);
            put<uint64_t>(g.lists + sh::dictionary_entries, moved);
            g.entries = moved;
        }));
        CHECK(g.entries != stale_entries && get<uint64_t>(stale_entries) == 0u);
    }

    uint64_t stale_save = 0u;
    uint64_t stale_order = 0u;
    CHECK(starts(8, [&] {
        stale_save = g.save;
        move_save(2, Place::block);
        stale_order = g.order;
        const uint64_t moved =
            make_array(old_alloc(array_bytes(sv::order_item, order_capacity), 2), order_class,
                       sv::order_item, order_capacity, order_capacity);
        std::memcpy(at_address(moved + sh::array_elements),
                    at_address(stale_order + sh::array_elements), sv::order_item * order_capacity);
        put<uint64_t>(g.save_owner + sv::owner_order, moved);
        g.order = moved;
    }));
    CHECK(saved_in(stale_save, unstarted_first, unstarted_slots).empty());
    CHECK(get<uint32_t>(stale_order + sh::array_elements) == lucia);

    uint64_t stale_phone = 0u;
    CHECK(starts(4, [&] {
        stale_phone = phone_list(hero_phone);
        const uint64_t moved = old_alloc(ts::hash_list_bytes, 2);
        std::memcpy(at_address(moved), at_address(stale_phone), ts::hash_list_bytes);
        set_phone_list(hero_phone, moved);
    }));
    CHECK(threads_on(hero_phone) == Messages{unstarted, lucia, cal});
    CHECK(phone_list(hero_phone) != stale_phone);
    CHECK(get<uint32_t>(stale_phone + sh::list_size) == 2u &&
          get<uint32_t>(stale_phone + sh::list_version) == 2u);
    return true;
}

bool test_start_changed_meanwhile_is_left()
{
    const auto left_alone = [](int at, const std::function<void()>& meanwhile) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        Started after{};
        g.during_allocation = [&](int n) {
            if (n != at)
                return;
            meanwhile();
            after = Started::now();
        };
        const Result result = add(native, u1);
        return refused(result) && gave_back() && !native.disabled.load() && g.faults.empty() &&
               Started::now() == after;
    };
    CHECK(left_alone(1, [] { add_thread(0x0000ABCDu, {c1}); }));
    CHECK(left_alone(4, [] { add_thread(0x0000ABCDu, {c1}); }));
    CHECK(left_alone(6, [] { add_thread(unstarted, {u1}); }));
    CHECK(left_alone(7, [] { set_slot(unstarted_first, u1); }));
    CHECK(left_alone(8, [] { set_order({lucia, cal, 0x0A0A0A0Au, 0x0B0B0B0Bu}); }));
    CHECK(left_alone(5, [] {
        const uint64_t list = phone_list(hero_phone);
        put<uint32_t>(get<uint64_t>(list + sh::list_items) + sh::array_elements + 8u, 0x0000ABCDu);
        put<uint32_t>(list + sh::list_size, 3u);
    }));
    return true;
}

bool test_start_without_an_object_refused()
{
    for (const bool array : {false, true}) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        const Started before = Started::now();
        if (array)
            g.alloc = Alloc::null;
        else
            g.object_alloc = Alloc::null;
        CHECK(refused(add(native, u1)));
        CHECK(gave_back());
        CHECK(g.calls.size() == (array ? 6u : 5u));
        CHECK(not_started(before));
        CHECK(!native.disabled.load());
    }
    return true;
}

bool test_unexpected_object_turns_the_native_off()
{
    for (const Alloc alloc : {Alloc::wrong_length, Alloc::outside}) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        const Started before = Started::now();
        g.object_alloc = alloc;
        CHECK(add(native, u1).status == VISE_ERR_INTERNAL);
        CHECK(g.calls == Calls{"enter:2", "lock@2", "new_object:list@2", "unlock@2", "leave"});
        CHECK(g.current_heap == 4 && g.lock_depth == 0);
        CHECK(not_started(before));
        CHECK(native.disabled.load());
    }
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const Started before = Started::now();
    g.alloc = Alloc::outside;
    CHECK(add(native, u1).status == VISE_ERR_INTERNAL);
    CHECK(g.calls ==
          Calls{"enter:2", "lock@2", "new_object:list@2", "new_array:1@2", "unlock@2", "leave"});
    CHECK(not_started(before));
    CHECK(native.disabled.load());
    return true;
}

bool test_message_already_shown_refused()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    CHECK(refused(add(native, m2)));
    CHECK(untouched());
    CHECK(added(add(native, m4)));
    g.calls.clear();
    CHECK(refused(add(native, m4)));
    CHECK(g.calls.empty());
    CHECK(messages_of(lucia) == Messages{m1, m2, m3, m4});
    return true;
}

bool test_no_tables_refused()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    g.tables = nullptr;
    CHECK(refused(add(native, m4)));
    CHECK(untouched());
    return true;
}

bool test_no_dictionary_refused()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    put<uint64_t>(g.entries + sh::array_element_class, address_of(&other_class));
    CHECK(refused(add(native, m4)));
    CHECK(g.calls.empty() && cards_marked() == 0 && g.current_heap == 4);
    return true;
}

bool test_two_dictionaries_refused()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const uint64_t second = make_dictionary();
    set_entry(second, 0u, lucia, make_list({m1}, 2, false));
    CHECK(refused(add(native, m4)));
    CHECK(untouched());
    return true;
}

bool test_heap_not_as_expected_refused()
{
    const auto refuses = [](const std::function<void()>& damage) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        damage();
        const Result result = add(native, m4);
        return refused(result) && g.calls.empty() && cards_marked() == 0 && g.faults.empty() &&
               !native.disabled.load();
    };
    const auto list = [] { return list_of(lucia); };
    const auto items = [&] { return get<uint64_t>(list() + sh::list_items); };

    CHECK(refuses([&] { put<uint64_t>(list(), address_of(&other_class)); }));
#if (defined(_WIN32) && defined(_MSC_VER)) || defined(__linux__)
    CHECK(refuses([&] { put<uint64_t>(list(), uint64_t{8}); }));
#endif
    CHECK(refuses([&] { put<uint64_t>(items(), uint64_t{0}); }));
    CHECK(refuses(
        [&] { put<uint64_t>(items() + sh::array_element_class, address_of(&other_class)); }));
    CHECK(refuses([&] { put<uint64_t>(items() + sh::array_element_size, uint64_t{8}); }));
    CHECK(refuses([&] { put<uint32_t>(list() + sh::list_size, 4u); }));
    CHECK(refuses([&] { put<uint32_t>(items() + sh::array_length, 9u); }));
    CHECK(refuses([&] {
        put<uint32_t>(items() + sh::array_length, text_message_max_list + 1u);
        put<uint32_t>(items() + sh::array_capacity, text_message_max_list + 1u);
    }));
    CHECK(refuses([&] {
        const uint64_t entry = entry_at(g.entries, 0u);
        put<uint64_t>(entry + sh::entry_value, address_of(&list_class));
    }));
    CHECK(refuses([&] { put<uint64_t>(list() + sh::list_items, address_of(&list_class)); }));
    CHECK(refuses([&] {
        const uint64_t block = list() & ~(sh::block_size - 1u);
        put<uint64_t>(block + sh::block_owner, address_of(&other_class) + sh::block_owner_bias);
    }));
    CHECK(refuses([] { put<uint32_t>(address_of(g.heaps[2]) + sh::heap_index, 1u); }));
    CHECK(refuses([] { set_entry(g.entries, g.entry_count++, lucia, list_of(cal)); }));
    CHECK(refuses([] { g.heap_base_value = 0u; }));
    CHECK(refuses([] { g.extent = 0u; }));
    return true;
}

bool test_only_readable_heap_is_searched()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    g.extent = young_bytes;
    CHECK(refused(add(native, m4)));
    CHECK(untouched());
    g.extent = heap_bytes;
    CHECK(added(add(native, m4)));
    return true;
}

bool test_list_in_another_heap()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    constexpr uint32_t in_one = 0x0000AAA1u;
    constexpr uint32_t in_zero = 0x0000AAA0u;
    constexpr uint32_t one_next = 0x50000001u;
    constexpr uint32_t zero_next = 0x50000002u;
    add_thread(in_one, {c1}, 1, false);
    const uint64_t young_list = add_thread(in_zero, {c1}, 0, true);
    add_thread_record(in_one, 20, 2);
    add_thread_record(in_zero, 22, 2);
    set_slot(20, c1);
    set_slot(22, c1);
    add_message(one_next, in_one);
    add_message(zero_next, in_zero);

    move_save(1);
    CHECK(added(add(native, one_next)));
    move_save(0, Place::young);
    CHECK(added(add(native, zero_next)));
    CHECK(g.calls == Calls{"enter:1", "lock@1", "new_array:2@1", "unlock@1", "leave",
                           "enter:0", "lock@0", "new_array:2@0", "unlock@0", "leave"});
    CHECK(messages_of(in_one) == Messages{c1, one_next});
    CHECK(messages_of(in_zero) == Messages{c1, zero_next});
    CHECK(saved_in(g.save, 20, 2) == Messages{c1, one_next});
    CHECK(saved_in(g.save, 22, 2) == Messages{c1, zero_next});
    CHECK(cards_marked() == 2);
    CHECK(card_of(young_list + sh::list_items) == 1u);
    CHECK(card_at_unlock(young_list + sh::list_items) == 1u);
    return true;
}

bool test_old_array_marks_no_card()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    g.alloc = Alloc::old;
    CHECK(added(add(native, m4)));
    CHECK(messages_of(lucia) == Messages{m1, m2, m3, m4});
    CHECK(cards_marked() == 0);
    return true;
}

bool test_list_that_moved_is_found_again()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const uint64_t stale = list_of(lucia);
    const uint64_t stale_items = get<uint64_t>(stale + sh::list_items);
    uint64_t moved = 0u;
    g.during_new_array = [&] {
        moved = make_list({m1, m2, m3}, 2, false);
        set_entry(g.entries, 0u, lucia, moved);
    };
    CHECK(added(add(native, m4)));
    CHECK(moved != 0u && list_of(lucia) == moved);
    CHECK(messages_in(moved) == Messages{m1, m2, m3, m4});
    CHECK(get<uint64_t>(moved + sh::list_items) == g.last_array);
    CHECK(get<uint64_t>(stale + sh::list_items) == stale_items);
    CHECK(get<uint32_t>(stale + sh::list_size) == 3u);
    CHECK(card_of(moved + sh::list_items) == 1u);
    CHECK(card_at_unlock(moved + sh::list_items) == 1u);
    CHECK(cards_marked() == 1);
    return true;
}

bool test_list_that_changed_meanwhile_is_left()
{
    const auto left_alone = [](const std::function<void()>& meanwhile, const Messages& after) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        const uint64_t slot_before = slot_at(g.save, lucia_first + 3);
        const uint64_t kept_before = get<uint64_t>(slot_before);
        uint64_t slot_after = 0u;
        uint64_t kept_after = 0u;
        g.during_new_array = [&] {
            meanwhile();
            slot_after = slot_at(g.save, lucia_first + 3);
            kept_after = get<uint64_t>(slot_after);
        };
        const Result result = add(native, m4);
        return refused(result) &&
               g.calls == Calls{"enter:2", "lock@2", "new_array:4@2", "unlock@2", "leave"} &&
               g.current_heap == 4 && g.lock_depth == 0 && cards_marked() == 0 &&
               messages_of(lucia) == after && !native.disabled.load() && slot_after != 0u &&
               get<uint64_t>(slot_after) == kept_after &&
               (slot_after == slot_before || get<uint64_t>(slot_before) == kept_before);
    };
    CHECK(left_alone([] { put<int32_t>(entry_at(g.entries, 0u) + sh::entry_hash_code, -1); }, {}));
    CHECK(left_alone([] { set_entry(g.entries, 0u, lucia, make_list({m1, m2}, 2, false)); },
                     {m1, m2}));
    CHECK(left_alone([] { set_entry(g.entries, 0u, lucia, make_list({m1, m2, m3, m5}, 2, false)); },
                     {m1, m2, m3, m5}));
    CHECK(left_alone([] { set_entry(g.entries, 0u, lucia, make_list({m1, m2, m4}, 2, false)); },
                     {m1, m2, m4}));
    CHECK(left_alone([] { set_entry(g.entries, 0u, lucia, make_list({m1, m2, m3}, 1, false)); },
                     {m1, m2, m3}));
    CHECK(left_alone([] { set_slot(lucia_first + 3, m5); }, {m1, m2, m3}));
    CHECK(left_alone([] { put<uint64_t>(g.save_owner, address_of(&other_class)); }, {m1, m2, m3}));
    CHECK(left_alone([] { move_save(1); }, {m1, m2, m3}));
    return true;
}

bool test_thread_with_no_free_slot_refused()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    constexpr uint32_t c3 = 0x20000003u;
    add_message(c3, cal);
    CHECK(added(add(native, c2)));
    g.calls.clear();
    CHECK(refused(add(native, c3)));
    CHECK(g.calls.empty());
    CHECK(messages_of(cal) == Messages{c1, c2});
    CHECK(saved_cal() == Messages{c1, c2});
    CHECK(slots_filled(g.save) == 5);
    CHECK(!native.disabled.load());
    return true;
}

bool test_saved_slots_not_as_expected_refused()
{
    const auto refuses = [](const std::function<void()>& damage, int slots) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        damage();
        const Result result = add(native, m4);
        return refused(result) && g.calls.empty() && cards_marked() == 0 && g.faults.empty() &&
               !native.disabled.load() && messages_of(lucia) == Messages{m1, m2, m3} &&
               slots_filled(g.save) == slots &&
               get<uint32_t>(slot_at(g.save, lucia_first + 3) + sv::slot_message) != m4;
    };
    const auto root = [] { return address_of(g.root.data()); };

    CHECK(refuses([] { set_slot(lucia_first + 3, m5); }, 5));
    CHECK(refuses([] { set_slot(lucia_first + 3, 0u, 1u); }, 5));
    CHECK(refuses([] { set_slot(lucia_first + 5, m5); }, 5));
    CHECK(refuses([] { set_slot(lucia_first + 1, m5); }, 4));
    CHECK(refuses([] { set_slot(lucia_first + 2, 0u, 0u); }, 3));
    CHECK(refuses([&] { put<uint16_t>(root() + tm::thread_count, uint16_t{0}); }, 4));
    CHECK(refuses([] { add_thread_record(lucia, 24, 4); }, 4));
    CHECK(refuses([] { put<uint32_t>(thread_record(lucia) + tm::thread_hash, cal); }, 4));
    CHECK(refuses([] { put<int32_t>(thread_record(lucia) + tm::thread_slot_count, 0); }, 4));
    CHECK(refuses([] { put<int32_t>(thread_record(lucia) + tm::thread_first_slot, -1); }, 4));
    CHECK(refuses(
        [] {
            put<int32_t>(thread_record(lucia) + tm::thread_first_slot,
                         static_cast<int32_t>(save_slots) - 2);
        },
        4));
    CHECK(refuses([&] { put<int32_t>(root() + tm::save_slots, 31); }, 4));
    CHECK(refuses([&] { put<int32_t>(root() + tm::save_slots, 0); }, 4));
    CHECK(refuses([] { put<uint64_t>(g.save_owner, address_of(&other_class)); }, 4));
    CHECK(refuses([] { put<int32_t>(g.save_owner + sv::owner_version, data_version + 1); }, 4));
    CHECK(refuses(
        [] { put<uint64_t>(g.save + sh::array_element_class, address_of(&other_class)); }, 4));
    CHECK(refuses([] { put<uint64_t>(g.save + sh::array_element_size, uint64_t{4}); }, 4));
    CHECK(refuses([] { put<uint64_t>(g.save_owner + sv::owner_slots, address_of(&list_class)); },
                  4));
    CHECK(refuses([] { make_save_owner(copy_save()); }, 4));
    CHECK(refuses([] { move_save(1); }, 4));
    CHECK(refuses([] { move_save(1, Place::block); }, 4));
    CHECK(refuses([] { move_save(0, Place::young); }, 4));
    const auto header = [] { return large_header_of(g.save); };
    CHECK(refuses([&] { put<uint64_t>(header() + sh::large_size, uint64_t{0x100}); }, 4));
    CHECK(refuses(
        [&] {
            put<uint64_t>(header() + sh::large_owner,
                          address_of(g.heaps[2]) + sh::block_owner_bias);
        },
        4));
    CHECK(refuses([&] { put<uint64_t>(header() + sh::large_owner, uint64_t{0}); }, 4));
    CHECK(refuses([&] { put<uint64_t>(header() + sh::large_distance, uint64_t{0x30}); }, 4));
    CHECK(refuses([&] { put<uint64_t>(header() + sh::large_distance, uint64_t{0}); }, 4));
    return true;
}

bool test_saved_slots_in_a_block_or_young()
{
    for (const Place place : {Place::block, Place::young}) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        const uint64_t stale = g.save;
        move_save(2, place);
        CHECK(added(add(native, m4)));
        CHECK(saved_lucia() == Messages{m1, m2, m3, m4});
        CHECK(messages_of(lucia) == Messages{m1, m2, m3, m4});
        CHECK(slots_filled(stale) == 4);
        CHECK(cards_marked() == 1);
    }
    return true;
}

bool test_large_object_flags_are_not_its_size()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const uint64_t header = large_header_of(g.save);
    put<uint64_t>(header + sh::large_size, get<uint64_t>(header + sh::large_size) | 2u);
    CHECK(added(add(native, m4)));
    CHECK(saved_lucia() == Messages{m1, m2, m3, m4});
    return true;
}

bool test_holder_at_the_end_of_the_heap_counts()
{
    const auto add_with_holder_at_end = [](uint64_t readable) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        const uint64_t copy = copy_save();
        const uint64_t holder = g.next_block;
        put<uint64_t>(holder, address_of(&save_owner_class));
        put<int32_t>(holder + sv::owner_version, data_version);
        put<uint64_t>(holder + sv::owner_slots, copy);
        g.extent = holder + readable - g.base;
        return add(native, m4);
    };
    CHECK(refused(add_with_holder_at_end(sv::owner_bytes)));
    CHECK(g.calls.empty() && messages_of(lucia) == Messages{m1, m2, m3} &&
          slots_filled(g.save) == 4);
    CHECK(refused(add_with_holder_at_end(sv::owner_bytes + 8u)));
    CHECK(g.calls.empty());
    CHECK(added(add_with_holder_at_end(sv::owner_bytes - 8u)));
    CHECK(messages_of(lucia) == Messages{m1, m2, m3, m4});
    return true;
}

bool test_save_array_nothing_holds_is_ignored()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const uint64_t stale = copy_save();
    CHECK(added(add(native, m4)));
    CHECK(saved_lucia() == Messages{m1, m2, m3, m4});
    CHECK(saved_in(stale, lucia_first, lucia_slots) == Messages{m1, m2, m3});
    CHECK(slots_filled(stale) == 4);
    return true;
}

bool test_saved_slots_that_moved_are_found_again()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const uint64_t stale = move_save(2, Place::young);
    uint64_t moved = 0u;
    g.during_new_array = [&] { moved = move_save(2, Place::block); };
    CHECK(added(add(native, m4)));
    CHECK(moved != 0u && moved != stale);
    CHECK(saved_in(moved, lucia_first, lucia_slots) == Messages{m1, m2, m3, m4});
    CHECK(saved_in(stale, lucia_first, lucia_slots) == Messages{m1, m2, m3});
    CHECK(slots_filled(stale) == 4);
    return true;
}

bool test_no_array_refused()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    g.alloc = Alloc::null;
    CHECK(refused(add(native, m4)));
    CHECK(g.calls == Calls{"enter:2", "lock@2", "new_array:4@2", "unlock@2", "leave"});
    CHECK(g.current_heap == 4 && g.lock_depth == 0);
    CHECK(messages_of(lucia) == Messages{m1, m2, m3});
    CHECK(cards_marked() == 0);
    CHECK(!native.disabled.load());
    return true;
}

bool test_unexpected_array_turns_the_native_off()
{
    for (const Alloc alloc : {Alloc::wrong_length, Alloc::outside}) {
        reset_fake();
        TextMessagesNative native;
        make_native(native);
        g.alloc = alloc;
        CHECK(add(native, m4).status == VISE_ERR_INTERNAL);
        CHECK(g.calls == Calls{"enter:2", "lock@2", "new_array:4@2", "unlock@2", "leave"});
        CHECK(g.current_heap == 4 && g.lock_depth == 0);
        CHECK(messages_of(lucia) == Messages{m1, m2, m3});
        CHECK(cards_marked() == 0);
        CHECK(native.disabled.load());
        g.calls.clear();
        g.alloc = Alloc::young;
        CHECK(add(native, m4).status == VISE_ERR_UNAVAILABLE);
        CHECK(g.calls.empty());
    }
    return true;
}

bool test_argument_and_thread_checks()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);

    NativeCallContext none;
    CHECK(text_message_add_native(&native, none) == VISE_ERR_INVALID_ARG);
    NativeCallContext two;
    two.push_u64(m4);
    two.push_u64(lucia);
    CHECK(text_message_add_native(&native, two) == VISE_ERR_INVALID_ARG);
    NativeCallContext wide;
    wide.push_u64((uint64_t{1} << 32) | m4);
    CHECK(text_message_add_native(&native, wide) == VISE_ERR_INVALID_ARG);
    CHECK(untouched());

    g.thread_ok = false;
    CHECK(add(native, m4).status == VISE_ERR_UNAVAILABLE);
    g.thread_ok = true;
    CHECK(untouched());

    CHECK(text_message_add_native(nullptr, none) == VISE_ERR_INTERNAL);
    const auto incomplete = [](const std::function<void(TextMessagesNative&)>& drop) {
        TextMessagesNative partial;
        make_native(partial);
        drop(partial);
        return add(partial, m4).status == VISE_ERR_INTERNAL && g.calls.empty();
    };
    CHECK(incomplete([](TextMessagesNative& n) { n.game.tables = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.array_type = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.heap_base = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.young_base = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.card_table = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.heaps = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.enter_heap = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.leave_heap = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.new_array = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.new_object = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.lock_heap = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.game.unlock_heap = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.thread_ready = nullptr; }));
    CHECK(incomplete([](TextMessagesNative& n) { n.readable_from = nullptr; }));
    CHECK(untouched());
    return true;
}

#if defined(_WIN32) && defined(_MSC_VER)
bool test_fault_gives_heap_back_and_disables()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    g.fault_in_new_array = true;
    CHECK(add(native, m4).status == VISE_ERR_INTERNAL);
    CHECK(g.calls == Calls{"enter:2", "lock@2", "new_array:4@2", "unlock@2", "leave"});
    CHECK(g.current_heap == 4 && g.lock_depth == 0);
    CHECK(g.faults == Calls{"new_array"});
    CHECK(native.disabled.load());
    CHECK(messages_of(lucia) == Messages{m1, m2, m3});
    CHECK(cards_marked() == 0);

    g.fault_in_new_array = false;
    g.calls.clear();
    CHECK(add(native, m4).status == VISE_ERR_UNAVAILABLE);
    CHECK(g.calls.empty());
    return true;
}

bool test_fault_in_lock_gives_heap_back()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    g.fault_in_lock = true;
    CHECK(add(native, m4).status == VISE_ERR_INTERNAL);
    CHECK(g.calls == Calls{"enter:2", "lock@2", "leave"});
    CHECK(g.current_heap == 4 && g.lock_depth == 0);
    CHECK(g.faults == Calls{"lock_heap"});
    CHECK(native.disabled.load());
    CHECK(messages_of(lucia) == Messages{m1, m2, m3});
    CHECK(cards_marked() == 0);
    return true;
}

bool test_fault_in_new_object_gives_heap_back()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    const Started before = Started::now();
    g.fault_in_new_object = true;
    CHECK(add(native, u1).status == VISE_ERR_INTERNAL);
    CHECK(g.calls == Calls{"enter:2", "lock@2", "new_object:list@2", "unlock@2", "leave"});
    CHECK(g.current_heap == 4 && g.lock_depth == 0);
    CHECK(g.faults == Calls{"new_object"});
    CHECK(native.disabled.load());
    CHECK(not_started(before));
    return true;
}

bool test_fault_while_searching_disables()
{
    reset_fake();
    TextMessagesNative native;
    make_native(native);
    put<uint64_t>(address_of(g.root.data()) + tm::group_data, uint64_t{16});
    CHECK(add(native, m4).status == VISE_ERR_INTERNAL);
    CHECK(g.faults == Calls{"tables"});
    CHECK(native.disabled.load());
    CHECK(g.calls.empty());
    CHECK(messages_of(lucia) == Messages{m1, m2, m3});
    return true;
}
#endif

bool test_addresses_from_profile()
{
    TextMessagesHook hook{};
    hook.tables = 0x100u;
    hook.array_type = 0x200u;
    hook.heap_base = 0x300u;
    hook.young_base = 0x400u;
    hook.card_table = 0x500u;
    hook.heaps = 0x600u;
    hook.enter_heap = 0x700u;
    hook.leave_heap = 0x800u;
    hook.new_array = 0x900u;
    hook.lock_heap = 0xA00u;
    hook.unlock_heap = 0xB00u;
    hook.new_object = 0xC00u;
    constexpr uint64_t image = 0x7FF600000000ull;
    TextMessagesGame game{};
    CHECK(resolve_text_messages(hook, image, 0x1000u, game));
    CHECK(address_of(game.tables) == image + 0x100u);
    CHECK(address_of(game.array_type) == image + 0x200u);
    CHECK(address_of(game.heap_base) == image + 0x300u);
    CHECK(address_of(game.young_base) == image + 0x400u);
    CHECK(address_of(game.card_table) == image + 0x500u);
    CHECK(address_of(game.heaps) == image + 0x600u);
    CHECK(address_of(reinterpret_cast<const void*>(game.enter_heap)) == image + 0x700u);
    CHECK(address_of(reinterpret_cast<const void*>(game.leave_heap)) == image + 0x800u);
    CHECK(address_of(reinterpret_cast<const void*>(game.new_array)) == image + 0x900u);
    CHECK(address_of(reinterpret_cast<const void*>(game.lock_heap)) == image + 0xA00u);
    CHECK(address_of(reinterpret_cast<const void*>(game.unlock_heap)) == image + 0xB00u);
    CHECK(address_of(reinterpret_cast<const void*>(game.new_object)) == image + 0xC00u);

    TextMessagesGame unused{};
    CHECK(!resolve_text_messages(hook, 0u, 0x1000u, unused));
    CHECK(!resolve_text_messages(hook, image, 0u, unused));
    CHECK(!resolve_text_messages(hook, image, 0xC00u, unused));
    for (uint32_t TextMessagesHook::* const field :
         {&TextMessagesHook::tables, &TextMessagesHook::array_type, &TextMessagesHook::heap_base,
          &TextMessagesHook::young_base, &TextMessagesHook::card_table, &TextMessagesHook::heaps,
          &TextMessagesHook::enter_heap, &TextMessagesHook::leave_heap,
          &TextMessagesHook::new_array, &TextMessagesHook::lock_heap,
          &TextMessagesHook::unlock_heap, &TextMessagesHook::new_object}) {
        TextMessagesHook missing = hook;
        missing.*field = 0u;
        CHECK(!resolve_text_messages(missing, image, 0x1000u, unused));
    }
    CHECK(unused.tables == nullptr && unused.new_array == nullptr && unused.unlock_heap == nullptr &&
          unused.new_object == nullptr);
    return true;
}

bool test_addresses_from_located_code()
{
    static constexpr const char* names[] = {"tables",     "array_type", "heap_base",  "young_base",
                                            "card_table", "heaps",      "enter_heap", "leave_heap",
                                            "new_array",  "lock_heap",  "unlock_heap",
                                            "new_object"};
    LocatorResult located{};
    located.ok = true;
    uint32_t rva = 0x1000u;
    for (const char* name : names)
        located.found.push_back(LocatedAddress{name, rva += 0x10u});
    located.found.push_back(LocatedAddress{"anchor", 0x9999u});

    TextMessagesHook hook{};
    CHECK(text_messages_from_located(located, hook));
    CHECK(hook.tables == 0x1010u);
    CHECK(hook.array_type == 0x1020u);
    CHECK(hook.heap_base == 0x1030u);
    CHECK(hook.young_base == 0x1040u);
    CHECK(hook.card_table == 0x1050u);
    CHECK(hook.heaps == 0x1060u);
    CHECK(hook.enter_heap == 0x1070u);
    CHECK(hook.leave_heap == 0x1080u);
    CHECK(hook.new_array == 0x1090u);
    CHECK(hook.lock_heap == 0x10A0u);
    CHECK(hook.unlock_heap == 0x10B0u);
    CHECK(hook.new_object == 0x10C0u);

    for (std::size_t drop = 0; drop < std::size(names); ++drop) {
        LocatorResult partial = located;
        partial.found.erase(partial.found.begin() + static_cast<std::ptrdiff_t>(drop));
        TextMessagesHook unused{};
        CHECK(!text_messages_from_located(partial, unused));
    }
    LocatorResult failed = located;
    failed.ok = false;
    TextMessagesHook unused{};
    CHECK(!text_messages_from_located(failed, unused));
    return true;
}

}  

int main()
{
    struct Test {
        const char* name;
        bool (*run)();
    };
    const Test tests[] = {
        {"add_appends_in_a_new_array", test_add_appends_in_a_new_array},
        {"add_twice_grows_twice", test_add_twice_grows_twice},
        {"message_past_a_full_group_is_found", test_message_past_a_full_group_is_found},
        {"unknown_message_refused", test_unknown_message_refused},
        {"unstarted_thread_is_started", test_unstarted_thread_is_started},
        {"started_thread_is_first_on_its_phones", test_started_thread_is_first_on_its_phones},
        {"start_refused_without_its_phones", test_start_refused_without_its_phones},
        {"old_objects_mark_no_card", test_old_objects_mark_no_card},
        {"start_refused_when_not_as_expected", test_start_refused_when_not_as_expected},
        {"start_finds_everything_again", test_start_finds_everything_again},
        {"start_changed_meanwhile_is_left", test_start_changed_meanwhile_is_left},
        {"start_without_an_object_refused", test_start_without_an_object_refused},
        {"unexpected_object_turns_the_native_off", test_unexpected_object_turns_the_native_off},
        {"message_already_shown_refused", test_message_already_shown_refused},
        {"no_tables_refused", test_no_tables_refused},
        {"no_dictionary_refused", test_no_dictionary_refused},
        {"two_dictionaries_refused", test_two_dictionaries_refused},
        {"heap_not_as_expected_refused", test_heap_not_as_expected_refused},
        {"only_readable_heap_is_searched", test_only_readable_heap_is_searched},
        {"list_in_another_heap", test_list_in_another_heap},
        {"old_array_marks_no_card", test_old_array_marks_no_card},
        {"list_that_moved_is_found_again", test_list_that_moved_is_found_again},
        {"list_that_changed_meanwhile_is_left", test_list_that_changed_meanwhile_is_left},
        {"thread_with_no_free_slot_refused", test_thread_with_no_free_slot_refused},
        {"saved_slots_not_as_expected_refused", test_saved_slots_not_as_expected_refused},
        {"holder_at_the_end_of_the_heap_counts", test_holder_at_the_end_of_the_heap_counts},
        {"save_array_nothing_holds_is_ignored", test_save_array_nothing_holds_is_ignored},
        {"saved_slots_that_moved_are_found_again", test_saved_slots_that_moved_are_found_again},
        {"saved_slots_in_a_block_or_young", test_saved_slots_in_a_block_or_young},
        {"large_object_flags_are_not_its_size", test_large_object_flags_are_not_its_size},
        {"no_array_refused", test_no_array_refused},
        {"unexpected_array_turns_the_native_off", test_unexpected_array_turns_the_native_off},
        {"argument_and_thread_checks", test_argument_and_thread_checks},
#if defined(_WIN32) && defined(_MSC_VER)
        {"fault_gives_heap_back_and_disables", test_fault_gives_heap_back_and_disables},
        {"fault_in_lock_gives_heap_back", test_fault_in_lock_gives_heap_back},
        {"fault_in_new_object_gives_heap_back", test_fault_in_new_object_gives_heap_back},
        {"fault_while_searching_disables", test_fault_while_searching_disables},
#endif
        {"addresses_from_profile", test_addresses_from_profile},
        {"addresses_from_located_code", test_addresses_from_located_code},
    };
    int failed = 0;
    for (const Test& test : tests) {
        if (!test.run()) {
            std::fprintf(stderr, "FAILED: %s\n", test.name);
            ++failed;
        }
    }
    if (failed == 0)
        std::printf("text messages: %zu tests passed\n", std::size(tests));
    return failed == 0 ? 0 : 1;
}
