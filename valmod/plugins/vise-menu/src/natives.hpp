#pragma once

#include <vise.hpp>

#include <array>
#include <cctype>
#include <cstdint>
#include <cstring>
#include <string_view>
#include <type_traits>

namespace vise_menu::natives {

namespace hash {

inline constexpr uint64_t PLAYER_PED_ID                      = 0x6471F11FF69D8A77ULL;  
inline constexpr uint64_t GET_PLAYER_PED                     = 0x2DFE46C8D8A0DAA1ULL;  
inline constexpr uint64_t PLAYER_ID                          = 0xBE0F39BFDF49C015ULL;  
inline constexpr uint64_t SET_MAX_WANTED_LEVEL               = 0x11DC91E6D75B42D3ULL;  
inline constexpr uint64_t GET_MAX_WANTED_LEVEL               = 0x1D4867B52FB3052EULL;  
inline constexpr uint64_t CLEAR_PLAYER_WANTED_LEVEL          = 0x6D738559B1B46693ULL;  
inline constexpr uint64_t GET_PLAYER_WANTED_LEVEL            = 0xF6740262543ACD06ULL;  
inline constexpr uint64_t SET_PLAYER_WANTED_LEVEL            = 0x88C97E5E37D82C5FULL;  
inline constexpr uint64_t SET_POLICE_IGNORE_PLAYER           = 0x3CDC5451252F7504ULL;  
inline constexpr uint64_t SET_EVERYONE_IGNORE_PLAYER         = 0x76DA47ADCB9CF589ULL;  
inline constexpr uint64_t SET_PLAYER_INVINCIBLE              = 0x7FB384F8DD8F14DFULL;  
inline constexpr uint64_t SET_WANTED_ACTION_IGNORED_FOR_PED  = 0xC6E004E4798B2EC7ULL;  
inline constexpr uint64_t SET_EXPLOSIVE_AMMO_CHEAT           = 0xFC2FB742A0E6A6F3ULL;  
inline constexpr uint64_t SET_FORCE_PLAYER_CHEAT_FLAG        = 0x080FFE81EDA3499EULL;  
inline constexpr uint64_t GET_PLAYERS_LAST_VEHICLE           = 0xF4F4E615D069188DULL;  
inline constexpr uint64_t GET_PLAYER_CHARACTER_HASH          = 0x6BB683FC651CCE47ULL;  
inline constexpr uint64_t GET_PARTNER_PLAYER_CHARACTER_HASH  = 0xD619914E19AA62DDULL;  
inline constexpr uint64_t GET_PARTNER_PED                    = 0xDA47D31E9BE29968ULL;  
inline constexpr uint64_t CHANGE_PLAYER_TO_PED               = 0x0AB768C90340657CULL;  
inline constexpr uint64_t GET_PLAYER_CHARACTER_SWAP_ACTIVE   = 0xDDDB538E4C474272ULL;  
inline constexpr uint64_t IS_PROTAGONIST_PED_READY_FOR_SWITCH = 0x317FC19343F91A7BULL;  
inline constexpr uint64_t QUERY_PERSCHAR_INDEX_FROM_HASH       = 0xCFF4391AEED220A9ULL;  
inline constexpr uint64_t PERSCHAR_GET_INDEX_FROM_PED          = 0xC2AFEF69CD5E1C47ULL;  
inline constexpr uint64_t GET_PERSCHAR_PED_INDEX               = 0x9351E011CE38F58EULL;  
inline constexpr uint64_t IS_PERSISTENT_CHARACTER_ENTITY_READY = 0xCD0642905E055F22ULL;  
inline constexpr uint64_t PERSCHAR_GET_INFO_HASH               = 0xE14D40F7F7B2B95DULL;  
inline constexpr uint64_t PERSCHAR_GET_CHARACTER_HASH          = PERSCHAR_GET_INFO_HASH;  
inline constexpr uint64_t PERSCHAR_CREATE_PERSISTENT_CHARACTER = 0x9A7C26AEB0891C98ULL;  
inline constexpr uint64_t PERSCHAR_IS_PERSISTENT_CHAR_VALID    = 0x6ECCAA0C7FF20C03ULL;  
inline constexpr uint64_t PERSCHAR_FORCE_DESPAWN               = 0x093C2D7884DFB077ULL;  
inline constexpr uint64_t PERSCHAR_FORCE_SPAWN                 = 0x88668B8DF3523C56ULL;  
inline constexpr uint64_t PERSCHAR_GET_OUTFIT                  = 0x8213FCAC2369AA2BULL;  
inline constexpr uint64_t PERSCHAR_SET_OUTFIT                  = 0x12E2F421D207632DULL;  
inline constexpr uint64_t IS_PED_READY_TO_RENDER               = 0x273014C35F437051ULL;  

inline constexpr uint64_t DOES_ENTITY_EXIST                  = 0xD1F0E9882BD42914ULL;  
inline constexpr uint64_t DELETE_ENTITY                      = 0x42E65B68B32C7387ULL;  
inline constexpr uint64_t DELETE_ENTITY_DEFERRED             = 0x18DF83E9A16B15F6ULL;  
inline constexpr uint64_t IS_ENTITY_A_PED                    = 0xD225B15A307E896EULL;  
inline constexpr uint64_t IS_ENTITY_A_VEHICLE                = 0xA03313B33C26950BULL;  
inline constexpr uint64_t IS_ENTITY_DEAD                     = 0x18AFB44582A4E077ULL;  
inline constexpr uint64_t GET_ENTITY_POPULATION_TYPE         = 0x492847A4521D779DULL;  
inline constexpr uint64_t SET_ENTITY_AS_MISSION_ENTITY       = 0xF7D1A79123E63D77ULL;  
inline constexpr uint64_t GET_ENTITY_COORDS                  = 0x6C660BB25792A0F9ULL;  
inline constexpr uint64_t SET_ENTITY_COORDS_NO_OFFSET        = 0x53E25C7ADC65CCAEULL;  
inline constexpr uint64_t SET_ENTITY_COORDS_HEADING_NO_OFF   = 0xA3DF0FC3F6E71CA9ULL;  
inline constexpr uint64_t GET_ENTITY_HEADING                 = 0x91D0AAF83DCF226AULL;  
inline constexpr uint64_t SET_ENTITY_HEADING                 = 0xBA3B9AE430D463F9ULL;  
inline constexpr uint64_t GET_ENTITY_ROTATION                = 0x3CD34B701F635079ULL;  
inline constexpr uint64_t SET_ENTITY_ROTATION                = 0x0121BBE16337CEB2ULL;  
inline constexpr uint64_t SET_ENTITY_INVINCIBLE              = 0x3BD903475A3C78C9ULL;  
inline constexpr uint64_t GET_ENTITY_CAN_BE_DAMAGED          = 0x0D0FFA028A20618CULL;  
inline constexpr uint64_t SET_ENTITY_PROOFS                  = 0x9076F4470511F663ULL;  
inline constexpr uint64_t SET_ENTITY_HEALTH                  = 0x742054EA53D89812ULL;  
inline constexpr uint64_t GET_ENTITY_HEALTH                  = 0x158C3F087DC97878ULL;  
inline constexpr uint64_t SET_ENTITY_VISIBLE                 = 0x37B27ED0E86B4B03ULL;  
inline constexpr uint64_t SET_ENTITY_VISIBLE_REAL            = 0x7CD027BC15860A21ULL;  
inline constexpr uint64_t SET_ENTITY_ALPHA                   = 0xE2618458F20896D4ULL;  
inline constexpr uint64_t RESET_ENTITY_ALPHA                 = 0xB88626548BB4610BULL;  
inline constexpr uint64_t SET_ENTITY_HAS_GRAVITY             = 0x5EF7C058F31248D7ULL;  
inline constexpr uint64_t SET_ENTITY_DYNAMIC                 = 0x09931CBB0403BB8CULL;  
inline constexpr uint64_t ACTIVATE_PHYSICS                   = 0x0F1DF8CF8EFCEE52ULL;  
inline constexpr uint64_t GET_ID_OF_THIS_THREAD              = 0x9410969FAAADA3CBULL;  
inline constexpr uint64_t SET_ENTITY_COLLISION               = 0xF6BAC47309907DF6ULL;  
inline constexpr uint64_t SET_ENTITY_COMPLETELY_DISABLE_COL  = 0xB7EC78A51FA7F137ULL;  
inline constexpr uint64_t FREEZE_ENTITY_POSITION             = 0x294E68AB82610485ULL;  
inline constexpr uint64_t GET_ENTITY_SPEED                   = 0x5ACC207E04945AEFULL;  
inline constexpr uint64_t GET_ENTITY_SPEED_VECTOR            = 0x95BE623A0D24F67EULL;  
inline constexpr uint64_t GET_ENTITY_FORWARD_VECTOR          = 0xA44F6468DBED263FULL;  
inline constexpr uint64_t SET_ENTITY_VELOCITY                = 0x91692E90E3664484ULL;  
inline constexpr uint32_t kDoesEntityExistArgCells           = 2u;  
inline constexpr uint32_t kDoesEntityExistRetCells           = 1u;
inline constexpr uint32_t kSetEntityVelocityArgCells         = 4u;  
inline constexpr uint32_t kSetEntityVelocityRetCells         = 0u;
inline constexpr uint32_t kSetEntityHeadingArgCells          = 3u;  
inline constexpr uint32_t kSetEntityHeadingRetCells          = 0u;
inline constexpr uint64_t GET_ENTITY_VELOCITY                = 0x27306B56B7FA2D4EULL;  
inline constexpr uint64_t GET_ENTITY_MODEL                   = 0x6DEF2C9A2589560CULL;  
inline constexpr uint64_t ATTACH_ENTITY_TO_ENTITY            = 0x54F86920946442C7ULL;  
inline constexpr uint64_t DETACH_ENTITY                      = 0x4071352C9B321629ULL;  
inline constexpr uint64_t SET_PLAYER_CONTROL                 = 0xD9EE36D7A7D55161ULL;  

inline constexpr uint64_t GET_PED_MAX_HEALTH                     = 0x17CDB10CB8FF5BE9ULL;  
inline constexpr uint64_t SET_PED_CONFIG_FLAG                    = 0x40BE3B9CE6EC01B3ULL;  
inline constexpr uint64_t GET_PED_CONFIG_FLAG                    = 0x376D4AEC811ACEE7ULL;  
inline constexpr uint64_t SET_PED_CAN_RAGDOLL                    = 0xA95AB1D54ED7C88FULL;  
inline constexpr uint64_t SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT = 0x16F545DA2066C11AULL;  
inline constexpr uint64_t SET_PED_GRAVITY                    = 0x495269F5600BB849ULL;  
inline constexpr uint64_t SET_PED_MOVE_RATE_OVERRIDE         = 0x5AF5C62EF7A407F0ULL;  
inline constexpr uint64_t CLEAR_PED_MOVE_RATE_OVERRIDE       = 0xA61F8F084BE6748AULL;  
inline constexpr uint64_t SET_SCRIPTED_PLAYER_MOVE_SPEED_MULTIPLIER   = 0x80F03F9F84F9BF26ULL;  
inline constexpr uint64_t RESET_SCRIPTED_PLAYER_MOVE_SPEED_MULTIPLIER = 0x4670BDA1B8A2937BULL;  
inline constexpr uint64_t RESTORE_PED_STAMINA                = 0x76405DE098A97F2FULL;  
inline constexpr uint64_t SET_STAMINA_DEPLETION_MULT         = 0x7A276DB410A5C2DDULL;  
inline constexpr uint64_t SET_STAMINA_RECHARGE_MULT          = 0xC5754B5BCBA36066ULL;  
inline constexpr uint64_t REFILL_BREATH                      = 0x16CA1E254AE061BDULL;  
inline constexpr uint64_t CLEAR_PED_BLOOD_DAMAGE             = 0x5A5BA7E8701DD98AULL;  
inline constexpr uint64_t CLEAR_PED_WETNESS                  = 0x255BC181638DF889ULL;  
inline constexpr uint64_t GET_PED_MAX_ARMOUR_BODY_PART       = 0x9B2B5774602469A3ULL;  
inline constexpr uint64_t GET_PED_TOTAL_ARMOUR               = 0x6FC6758E4241EB7CULL;  
inline constexpr uint64_t FORCE_SET_PED_ARMOUR_ON_BODY_PART  = 0xD4074D363491668FULL;  
inline constexpr uint64_t SET_PED_ARMOUR_ZONE_HEALTH         = 0xC3357AF4A6E5DEC9ULL;  
inline constexpr uint64_t GET_VEHICLE_PED_IS_USING           = 0xE5D157829F6B52FEULL;  
inline constexpr uint64_t TASK_WARP_PED_INTO_VEHICLE         = 0xEE3A097B6582F6EBULL;  
inline constexpr uint64_t GET_PED_IN_VEHICLE_SEAT            = 0x8F49AC9944BF22DDULL;  
inline constexpr uint64_t SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE = 0xE4B883B7859ACA96ULL;  
inline constexpr uint64_t REMOVE_PED_ALL_WEAPONS             = 0x85733301156C236FULL;  
inline constexpr uint64_t CLEAR_PED_TASKS_IMMEDIATELY        = 0x834CDF67555CB075ULL;  
inline constexpr uint64_t TASK_START_SCENARIO_IN_PLACE_HASH  = 0xEDD6EAB0ADB4ABC9ULL;  
inline constexpr uint64_t IS_PED_RUNNING                     = 0xE890D75D3AD79003ULL;  
inline constexpr uint64_t IS_PED_SPRINTING                   = 0xD3F03E97A81BA832ULL;  
inline constexpr uint64_t IS_PED_RAGDOLL                     = 0xA7E3A4AAB81B1688ULL;  
inline constexpr uint64_t IS_PED_FALLING                     = 0x0E3B205C046D5EFDULL;  
inline constexpr uint64_t IS_PED_SWIMMING                    = 0xED6A4B3D621CD89CULL;  
inline constexpr uint64_t IS_PED_FLEEING                     = 0xC7E07B7D44331FF4ULL;  
inline constexpr uint64_t SET_PED_FLEE_ATTRIBUTES            = 0x837128368F5D2EECULL;  
inline constexpr uint64_t SET_BLOCKING_OF_NON_TEMPORARY_EVENTS = 0x9268240B607556B2ULL;  
inline constexpr uint64_t IS_PED_SHOOTING                    = 0x32F80E5ECB9E97D7ULL;  
inline constexpr uint64_t SET_DAMAGE_MODIFIER_FOR_DAMAGE_TYPE = 0x382010F8E2E729CBULL;  
inline constexpr uint64_t GET_DAMAGE_MODIFIER_FOR_DAMAGE_TYPE = 0xF5F81D30CBD8EC18ULL;  
inline constexpr uint64_t CREATE_GRAVITY_WELL                = 0xCF8DF71A16CBEA4CULL;  

inline constexpr uint64_t CREATE_PED_OUTFIT                  = 0xC3A8018F37C83A00ULL;  
inline constexpr uint64_t CREATE_PED_OUTFIT_VARIANT          = 0x84FAC91ED5FE7B56ULL;  
inline constexpr uint64_t CREATE_VEHICLE_ASYNC               = 0xE964952958DEF7B3ULL;  
inline constexpr uint64_t GIVE_ITEM_TO_PED_ASYNC             = 0xF6B90B9A3B4F8493ULL;  
inline constexpr uint64_t DELETE_PED                         = 0x066C9A3A33F10EBFULL;  
inline constexpr uint64_t GET_PED_GROUP_INDEX                = 0x4B18598A0E9D1ECCULL;  
inline constexpr uint64_t CREATE_GROUP                       = 0xF011E5C26FC8F141ULL;  
inline constexpr uint64_t DOES_GROUP_EXIST                   = 0x060BF4418394F3DDULL;  
inline constexpr uint64_t SET_PED_AS_GROUP_LEADER            = 0xAB9A0431D587E69FULL;  
inline constexpr uint64_t SET_PED_AS_GROUP_MEMBER            = 0x9A24CE4A60CB7F01ULL;  
inline constexpr uint64_t REMOVE_PED_FROM_GROUP              = 0x04EB943D128BFF80ULL;  
inline constexpr uint64_t SET_GROUP_FORMATION                = 0x508173E131D0A03CULL;  
inline constexpr uint64_t SET_GROUP_SEPARATION_RANGE         = 0x73011B1BBEFD387AULL;  
inline constexpr uint64_t SET_PED_CAN_TELEPORT_TO_LEADER     = 0x4C0DB9B8D1D0BDBFULL;  
inline constexpr uint64_t SET_PED_KEEP_TASK                  = 0xF043FD1068E2C789ULL;  
inline constexpr uint64_t GET_PED_RELATIONSHIP_GROUP_HASH    = 0x9D26A0FB82422FB7ULL;  
inline constexpr uint64_t SET_PED_RELATIONSHIP_GROUP_HASH    = 0x7D62226D37F58B53ULL;  
inline constexpr uint64_t SET_PED_RELATIONSHIP_GROUP_DEFAULT = 0xAE786617524C0DF9ULL;  
inline constexpr uint64_t SET_PED_COMBAT_ATTRIBUTES          = 0xF86A1FE660886B8CULL;  
inline constexpr uint64_t SET_PED_COMBAT_ABILITY             = 0xC94D0257389DD3F2ULL;  
inline constexpr uint64_t SET_PED_ACCURACY                   = 0xE2B62149851047A3ULL;  
inline constexpr uint64_t BUDDY_ADD_PED                      = 0xCB3636BCC4F7AAC1ULL;  
inline constexpr uint64_t SET_ENABLE_BUDDY_MODE              = 0xBF113FA5B6CEF325ULL;  
inline constexpr uint64_t GET_CLOSEST_PED                    = 0x58807E9B3CC54789ULL;  
inline constexpr uint64_t IS_PED_A_PLAYER                    = 0x73934974EDACB3CBULL;  
inline constexpr uint64_t GET_PED_BONE_COORDS                = 0xBF1794B1E83F8039ULL;  
inline constexpr uint64_t GET_PED_NEARBY_PEDS                = 0x8173B594DC070A03ULL;  
inline constexpr uint64_t GET_PED_NEARBY_VEHICLES            = 0x05DEF27D30079634ULL;  

inline constexpr uint64_t SET_PRESET_OUTFIT_FOR_PED          = 0x047A20AA90AD25A6ULL;  
inline constexpr uint64_t GET_EQUIPPED_OUTFIT_FOR_PED        = 0xC876053467457493ULL;  
inline constexpr uint64_t REMOVE_OUTFIT_KIT_FROM_PED         = 0xD91AA37E72B91618ULL;  
inline constexpr uint64_t REQUEST_OUTFIT_COLLECTION          = 0xF3C87E2F9F2FF6B1ULL;  
inline constexpr uint64_t COPY_PED_OUTFIT_TO_COLLECTION      = 0xB50C7619AE6B8700ULL;  
inline constexpr uint64_t COPY_APPEARANCE_OF_PED_TO_COLL     = 0xC4A66B60B1AB2291ULL;  
inline constexpr uint64_t FORCE_APPLY_OUTFIT_FROM_COLL       = 0x445E49C55E96BD9EULL;  
inline constexpr uint64_t FORCE_APPLY_OUTFIT_AND_OV_FROM_COLL= 0xE8D8030504D180D3ULL;  
inline constexpr uint64_t GET_APPEARANCE_OF_OUTFIT_COLLECTION= 0xAFA09F8BEEEE7FB7ULL;  
inline constexpr uint64_t HAS_OUTFIT_REQUEST_LOADED          = 0xFCB8DFE9665755DBULL;  
inline constexpr uint64_t RELEASE_OUTFIT_REQUEST             = 0x73D9CF64D8561193ULL;  
inline constexpr uint64_t APPLY_OUTFIT_REQUEST_TO_PED        = 0x33E80177B03DA5B6ULL;  
inline constexpr uint64_t FILL_OUTFIT_COLLECTION_WITH_FILTER = 0xA490361132B4E30AULL;  
inline constexpr uint64_t GET_DEFAULT_OUTFIT_COLL_PERSCHAR   = 0x9FB536C1F4096ED3ULL;  
inline constexpr uint64_t RELEASE_OUTFIT_COLLECTION          = 0x8D7FC24751107432ULL;  
inline constexpr uint64_t INSERT_OUTFIT_COLLECTION_ITEM      = 0x702229C7017811F7ULL;  
inline constexpr uint64_t REMOVE_OUTFIT_COLLECTION_ITEM      = 0x015459341C6A1F83ULL;  
inline constexpr uint64_t REMOVE_OUTFIT_COLL_ITEMS_WITH_TAG  = 0xE046A2B252AF148FULL;  
inline constexpr uint64_t SET_OUTFIT_DIRT_LEVEL              = 0x93CA7214A2F6FBF2ULL;  
inline constexpr uint64_t CLEAR_PED_ENV_DIRT                 = 0x597BAD5A9A7A26AAULL;  
inline constexpr uint64_t GET_PED_DIRT_LEVEL                 = 0xE9FD50E9639E69CCULL;  
inline constexpr uint64_t SET_OUTFIT_WETNESS_LEVEL           = 0xF035151831499B64ULL;  
inline constexpr uint64_t SET_PED_WETNESS_AMOUNT             = 0x8F175D3406300A44ULL;  
inline constexpr uint64_t GET_PED_WETNESS_AMOUNT             = 0x4C68AA237855126AULL;  
inline constexpr uint64_t SET_PED_HAIR_WETNESS               = 0x10128FD6A87EE4A5ULL;  
inline constexpr uint64_t SET_PED_SWEAT                      = 0xA69C82E0D84FBFA0ULL;  
inline constexpr uint64_t CLEAR_PED_SWEAT                    = 0xEBD9415696ACCF5CULL;  
inline constexpr uint64_t GET_PED_SWEAT                      = 0x3EBFABE9D5A7677EULL;  
inline constexpr uint64_t SET_PLAYER_FACIAL_MOOD             = 0x59791CA11BEAE9E6ULL;  
inline constexpr uint64_t CLEAR_PLAYER_FACIAL_MOOD           = 0xCFD4D778F92C407CULL;  
inline constexpr uint64_t KNOCK_OFF_PED_PROP                 = 0xC99EA0B790287E95ULL;  
inline constexpr uint64_t RESET_ALL_PED_PROPS_VISIBILITY     = 0xCAFC7CEBDD4BECF4ULL;  

inline constexpr uint64_t CREATE_OBJECT                      = 0x62D7F2A8EC299D67ULL;  
inline constexpr uint64_t CREATE_OBJECT_NO_OFFSET            = 0xB5D931480F975EE7ULL;  
inline constexpr uint64_t DELETE_OBJECT                      = 0x78DD3D9C6CE6EBD9ULL;  
inline constexpr uint64_t PLACE_OBJECT_ON_GROUND_PROPERLY    = 0x11DF055CA757AF15ULL;  
inline constexpr uint64_t GET_CLOSEST_OBJECT_OF_TYPE         = 0xB6C9BC961EBC05DDULL;  

inline constexpr uint64_t SET_VEHICLE_FIXED                  = 0x562E51A9867EED7DULL;  
inline constexpr uint64_t IS_VEHICLE_TYRE_BURST              = 0x0522993D57192214ULL;  
inline constexpr uint64_t SET_VEHICLE_TYRE_FIXED             = 0xE96DF8FD94B93678ULL;  
inline constexpr uint64_t SET_VEHICLE_DIRT_LEVEL             = 0x116EA2F58A73CB9FULL;  
inline constexpr uint64_t SET_VEHICLE_TYRES_CAN_BURST        = 0xCAEF901A142F5B16ULL;  
inline constexpr uint64_t SET_VEHICLE_ON_GROUND_PROPERLY     = 0xFE1F80AD8D9CCCDAULL;  
inline constexpr uint64_t IS_VEHICLE_ON_ALL_WHEELS           = 0xD69AB11FF2A2EE6AULL;  
inline constexpr uint64_t SET_VEHICLE_FORWARD_SPEED          = 0x60ED09180606D50BULL;  
inline constexpr uint64_t SET_VEHICLE_ENGINE_ON              = 0x3465D18749B305EBULL;  
inline constexpr uint64_t SET_VEHICLE_ENGINE_HEALTH          = 0x74B9AB107423A466ULL;  
inline constexpr uint64_t GET_VEHICLE_ENGINE_HEALTH          = 0xBC4DDF7E6F240053ULL;  
inline constexpr uint64_t SET_VEHICLE_BODY_HEALTH            = 0x0D73985FAA33551BULL;  
inline constexpr uint64_t GET_VEHICLE_BODY_HEALTH            = 0x81CC3E91BDEEC47AULL;  
inline constexpr uint64_t SET_VEHICLE_PETROL_TANK_HEALTH     = 0x1C4136B3954D6E71ULL;  
inline constexpr uint64_t GET_VEHICLE_PETROL_TANK_HEALTH     = 0x92AF6741E1A564CAULL;  
inline constexpr uint64_t SET_VEHICLE_STRONG                 = 0x36077FC254CEAAEAULL;  
inline constexpr uint64_t SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED = 0x17EEABE3B407ECE5ULL;  
inline constexpr uint64_t SET_VEHICLE_DEFORMATION_DISABLED   = 0xDD0FC4180A6C4582ULL;  
inline constexpr uint64_t SHIELD_VEHICLE_PROOFS              = 0x05ACF97CB2FF90DCULL;  
inline constexpr uint64_t SET_VEHICLE_DOORS_LOCKED           = 0xF8A2AA2669087595ULL;  
inline constexpr uint64_t SET_VEHICLE_DOORS_LOCKED_FOR_PED   = 0x88EA2F09E464074EULL;  
inline constexpr uint64_t SET_VEHICLE_OUT_OF_CONTROL         = 0x6F3C6EA75E7D4D13ULL;  
inline constexpr uint64_t EXPLODE_VEHICLE                    = 0x13A896288A231261ULL;  
inline constexpr uint64_t SET_VEHICLE_HOTWIRE_A              = 0xE0EF4FFB6A7C23C7ULL;  
inline constexpr uint64_t SET_VEHICLE_HOTWIRE_B              = 0xEF7185CF3B34C7C6ULL;  
inline constexpr uint64_t SET_VEHICLE_GRAVITY                = 0x588ADBCC60B33179ULL;  
inline constexpr uint64_t MODIFY_VEHICLE_TOP_SPEED           = 0x8B353295CA526C73ULL;  
inline constexpr uint64_t SET_VEHICLE_CHEAT_POWER_INCREASE   = 0xAD41E5E73182066BULL;  
inline constexpr uint64_t SET_VEHICLE_DOOR_OPEN              = 0x5B98DBEDAAF31C6DULL;  
inline constexpr uint64_t SET_VEHICLE_DOORS_SHUT             = 0xA4EE0DA55B00329BULL;  
inline constexpr uint64_t GET_NUMBER_OF_VEHICLE_DOORS        = 0x187C68171888220CULL;  
inline constexpr uint64_t DOES_VEHICLE_HAVE_DOOR             = 0x668E1BDBC2DA5019ULL;  
inline constexpr uint64_t IS_VEHICLE_DOOR_DAMAGED            = 0x1CCF9BB8A9653CFAULL;  
inline constexpr uint64_t SET_VEHICLE_LIGHTS                 = 0x6AD351829D60F5F1ULL;  
inline constexpr uint64_t SET_VEHICLE_INDICATOR_LIGHTS       = 0x1561A233A564614AULL;  
inline constexpr uint64_t SET_VEHICLE_INTERIOR_LIGHT         = 0x0A0EB658A09199B2ULL;  
inline constexpr uint64_t SET_VEHICLE_HANDBRAKE              = 0x3B1668EF6E41AE51ULL;  
inline constexpr uint64_t SET_VEHICLE_BURNOUT                = 0x7DC679BC88D6D0F1ULL;  
inline constexpr uint64_t SET_VEHICLE_MOD_ADD                = 0xF8D9720AB9633C40ULL;  
inline constexpr uint64_t SET_VEHICLE_MOD_REMOVE             = 0xBAF45734DD937C4EULL;  
inline constexpr uint64_t IS_MOD_INSTALLED_ON_VEHICLE        = 0x2A3EF9B7C56C783AULL;  
inline constexpr uint64_t GET_CURRENT_MOD_ITEM_IN_SLOT       = 0x5F92584040AFFA8BULL;  
inline constexpr uint64_t SET_NITROUS_LEVEL                  = 0xF8608BD96BB7A1E7ULL;  
inline constexpr uint64_t HAS_NITROUS                        = 0xCAC43A3DF62352DDULL;  
inline constexpr uint64_t IS_NITROUS_ACTIVE                  = 0x6A3A984C13B3B0E7ULL;  
inline constexpr uint64_t OVERRIDE_NITROUS_CAPACITY          = 0x20040CD6E8318D64ULL;  
inline constexpr uint64_t GET_VEHICLE_PETROL_CAPACITY_AND_LEVEL = 0x9D3825FF88C2ACF0ULL;  
inline constexpr uint64_t SET_PETROL_LEVEL_FRACTION          = 0x27AF2B2CB362AC7BULL;  
inline constexpr uint64_t SET_MIN_PETROL_LEVEL_FRACTION      = 0x6B5AE56CDDA2D72AULL;  
inline constexpr uint64_t SET_VEHICLE_SIREN                  = 0xBF8DB1700AE93DC1ULL;  
inline constexpr uint64_t IS_VEHICLE_SIREN_ON                = 0x2BD8340A7E0612F6ULL;  
inline constexpr uint64_t IS_VEHICLE_SIREN_AUDIO_ON          = 0xC32047AEEAF9E21BULL;  
inline constexpr uint64_t SET_VEHICLE_HAS_MUTED_SIRENS       = 0xA8F21F3C1960BF50ULL;  
inline constexpr uint64_t SET_VEHICLE_FULLBEAM               = 0x9408EC238C9C66B2ULL;  
inline constexpr uint64_t SET_VEHICLE_ALL_LIGHTS_ON          = 0x330984446DA4D737ULL;  
inline constexpr uint64_t GET_LIGHTS_STATE                   = 0x67AB7A0838693A63ULL;  
inline constexpr uint64_t SET_LIGHTS_STATE                   = 0x322DBCF7D628E999ULL;  
inline constexpr uint64_t SET_LIGHTS_TO_CONTROL_INPUT_STATE  = 0xE4DD7ADCA161102BULL;  
inline constexpr uint64_t SHIFT_VEHICLE_INTERIOR_LIGHT_INTENSITY = 0xAB0EAE71BC5183FCULL;  
inline constexpr uint64_t GET_VEHICLE_DIRT_LEVEL             = 0x08DEC77710F86AAAULL;  
inline constexpr uint64_t SET_INTERIOR_DIRT_LEVEL            = 0x5575CDEB38C8B5A0ULL;  
inline constexpr uint64_t GET_INTERIOR_DIRT_LEVEL            = 0x5F025CB9FDEB6D7DULL;  
inline constexpr uint64_t RESET_ALL_VEHICLE_DIRT             = 0x64F3F1110638A77EULL;  
inline constexpr uint64_t GET_VEHICLE_ENVEFF_SCALE           = 0xC69FD0AC27EBDCDCULL;  
inline constexpr uint64_t GET_VEHICLE_PLATE_TYPE             = 0x326D86CE4371B078ULL;  
inline constexpr uint64_t RESET_VEHICLE_NUMBER_PLATE_TEXT    = 0x627BE048D91DF1C7ULL;  
inline constexpr uint64_t SET_VEHICLE_TYRE_BULLETPROOF       = 0x066BB7701A1F08A3ULL;  
inline constexpr uint64_t GET_PURCHASABLE_PAINT_RGB          = 0xCC9674C536710C5CULL;  
inline constexpr uint64_t APPLY_VEHICLE_PRESET_BY_HASH       = 0x6641A3E95C5A9BCFULL;  
inline constexpr uint64_t SET_VEHICLE_MOD_KIT                = 0x3A33F4F946FA55EEULL;  
inline constexpr uint64_t GET_VEHICLE_MOD_ITEM_SLOT          = 0xAC7E989CA0303B7AULL;  
inline constexpr uint64_t GET_VEHICLE_WINDOW_TINT            = 0x7B4F18B61EF608ECULL;  
inline constexpr uint64_t GET_MUD_LEVEL                      = 0x0A701377E82B5CF3ULL;  
inline constexpr uint64_t SET_MUD_LEVEL_FOR_VEHICLE          = 0x9B34CD75B2EA1B68ULL;  
inline constexpr uint64_t SET_INTERIOR_DIRT_COLOUR           = 0xF572D40E6E37C972ULL;  
inline constexpr uint64_t GET_VEHICLE_WHEEL_COUNT            = 0x3FFEBA819F9FD60AULL;  
inline constexpr uint64_t RESET_VEHICLE_WHEELS               = 0x2D591A002FDD2F1DULL;  
inline constexpr uint64_t SET_VEHICLE_WHEELS_CAN_BREAK       = 0xFD8A04887C6EC83BULL;  
inline constexpr uint64_t DOES_VEHICLE_HAVE_ROOF             = 0x1D786AA96BCE2FAFULL;  
inline constexpr uint64_t IS_VEHICLE_A_CONVERTIBLE           = 0x4393C2F18484220CULL;  
inline constexpr uint64_t GET_CONVERTIBLE_ROOF_STATE         = 0xB0FD0B996326BA85ULL;  
inline constexpr uint64_t LOWER_CONVERTIBLE_ROOF             = 0x2B04D92D74EB602DULL;  
inline constexpr uint64_t RAISE_CONVERTIBLE_ROOF             = 0x7B979FB614C5499EULL;  
inline constexpr uint64_t SET_VEHICLE_HAS_UNBREAKABLE_LIGHTS = 0xFD75FA0D36FC7AA1ULL;  
inline constexpr uint64_t DELETE_VEHICLE                     = 0x73B58F071DF56F62ULL;  

inline constexpr uint64_t IS_WEAPON_VALID                    = 0xA30CCB4C6C838EE9ULL;  
inline constexpr uint64_t HAS_PED_GOT_WEAPON                 = 0x770BD74372134FD0ULL;  
inline constexpr uint64_t IS_PED_CARRYING_WEAPON             = 0x2BD74AAD0D65E791ULL;  
inline constexpr uint64_t GET_CURRENT_PED_WEAPON             = 0x465FE2ABC5781BB4ULL;  
inline constexpr uint64_t SET_CURRENT_PED_WEAPON             = 0xAB6883F352096D4DULL;  
inline constexpr uint64_t SET_PED_INFINITE_AMMO_ALL          = 0xB97496400434A90CULL;  
inline constexpr uint64_t SET_PED_INFINITE_AMMO_CLIP         = 0x494358BE0455E1F9ULL;  
inline constexpr uint64_t REMOVE_ALL_PED_WEAPONS_OF_CATEGORY = 0xB6BD7F776A5B4AECULL;  
inline constexpr uint64_t REMOVE_PED_WEAPONS_OF_TYPE         = 0xEA2BB98924C11E6CULL;  
inline constexpr uint64_t GET_PED_AMMO_TYPE_FROM_WEAPON      = 0xCD94608B80152C74ULL;  
inline constexpr uint64_t GET_MAX_AMMO                       = 0x85DF36CC23E9EDD3ULL;  
inline constexpr uint64_t SET_PED_AMMO_BY_TYPE               = 0xEE189281A02E1E0FULL;  
inline constexpr uint64_t REFILL_CURRENT_WEAPON_AMMO         = 0x543FAA0BF5D54848ULL;  
inline constexpr uint64_t ADD_EXPLOSION                      = 0x6256DACF8290A709ULL;  
inline constexpr uint64_t STOP_FIRE_IN_RANGE                 = 0x42BDE8F724C70DB8ULL;  
inline constexpr uint64_t REMOVE_DECALS_IN_RANGE             = 0xFD6FD4BF7921A605ULL;  

inline constexpr uint64_t INVENTORY_GET_INVENTORY_ID_FROM_PED    = 0x5C09919CEC2DCB5DULL;  
inline constexpr uint64_t INVENTORY_GUID_FROM_ITEM               = 0xE7A37576779202C1ULL;  
inline constexpr uint64_t INVENTORY_GET_INVENTORY_ITEM           = 0x3B546F7668FF1710ULL;  
inline constexpr uint64_t INVENTORY_GET_ITEM_CHILD               = 0xD4C7C4BB3265B7A0ULL;  
inline constexpr uint64_t INVENTORY_EQUIP_ITEM_WITH_GUID         = 0x7AD89F2F8CBCEE1DULL;  
inline constexpr uint64_t INVENTORY_GET_ITEM_QUANTITY_IN_PATHSET = 0xF130826A5222E183ULL;  
inline constexpr uint64_t SET_LONGARM_CARRY_LIMIT                = 0x8534B36C6846E0EFULL;  
inline constexpr uint64_t RESET_LONGARM_CARRY_LIMIT              = 0xE099B0504524EC04ULL;  

inline constexpr uint64_t REQUEST_MODEL                      = 0x9DB903CF05D701C5ULL;  
inline constexpr uint64_t HAS_MODEL_LOADED                   = 0x622A2E49ED7C4747ULL;  
inline constexpr uint64_t SET_MODEL_AS_NO_LONGER_NEEDED      = 0xD742B065B5269106ULL;  
inline constexpr uint64_t IS_MODEL_VALID                     = 0xF848F103C6D37271ULL;  
inline constexpr uint64_t IS_MODEL_A_PED                     = 0x292E82253C0F6216ULL;  
inline constexpr uint64_t IS_MODEL_A_VEHICLE                 = 0xD21824F5CAB09D98ULL;  
inline constexpr uint64_t IS_THIS_MODEL_AN_OBJECT            = 0xF3059961D8B11E46ULL;  
inline constexpr uint64_t GET_MODEL_DIMENSIONS               = 0x2FAB58182347222AULL;  
inline constexpr uint64_t REQUEST_MODEL_ASYNC                = 0x8D3BF9249A7145EEULL;  
inline constexpr uint64_t REQUEST_COLLISION_AT_COORD         = 0x9D5FCC36F5C8DF0EULL;  
inline constexpr uint64_t REQUEST_ADDITIONAL_COLLISION       = 0xAF2E76B07C5728E9ULL;  
inline constexpr uint64_t HAS_COLLISION_LOADED_AT_POS        = 0xEC63BA54940423B9ULL;  
inline constexpr uint64_t LOAD_SCENE_START_SPHERE            = 0x40D0E830AEC0755AULL;  
inline constexpr uint64_t LOAD_SCENE_STOP                    = 0x63C1863CA574FEE6ULL;  
inline constexpr uint64_t IS_LOAD_SCENE_ACTIVE               = 0x3888A0D530BA20AFULL;  
inline constexpr uint64_t IS_LOAD_SCENE_LOADED               = 0xA3F8F868F6F608E4ULL;  
inline constexpr uint64_t IS_PLAYER_SWITCH_IN_PROGRESS       = 0xAD6886E212DF34E0ULL;  
inline constexpr uint64_t SET_FOCUS_POS_AND_VEL              = 0x99BABF1DDA091077ULL;  
inline constexpr uint64_t CLEAR_FOCUS                        = 0x1B6C104179335083ULL;  

inline constexpr uint64_t IS_WAYPOINT_ACTIVE                 = 0x3954A11BDFD4E440ULL;  
inline constexpr uint64_t GET_WAYPOINT_COORDS                = 0x3C0878C4D64CF2F8ULL;  
inline constexpr uint64_t BLIP_ADD_FOR_COORDS                = 0x09692FFDAAB262ACULL;  
inline constexpr uint64_t BLIP_ADD_FOR_ENTITY                = 0x2591839EDC08B3D0ULL;  
inline constexpr uint64_t DOES_BLIP_EXIST                    = 0xBF7F4C4E327D05E8ULL;  
inline constexpr uint64_t REMOVE_BLIP                        = 0xB8555AB50D3C3625ULL;  
inline constexpr uint64_t SET_BLIP_SPRITE                    = 0xF812ADA38B08B2CDULL;  
inline constexpr uint64_t SET_BLIP_COORDS                    = 0x1DC2B631B0098B0AULL;  
inline constexpr uint64_t BLIP_OVERRIDE_COLOUR               = 0xB8122E322D15FD34ULL;  
inline constexpr uint64_t SET_BLIP_SCALE                     = 0x84D05DA82C78BBE9ULL;  
inline constexpr uint64_t GET_BLIP_FROM_ENTITY               = 0x4292902F92D3BE57ULL;  
inline constexpr uint64_t GET_GROUND_Z_AND_NORMAL            = 0x9CE61954D5D63565ULL;  
inline constexpr uint64_t GET_GAMEPLAY_CAM_COORD             = 0xF467A691A6ACDFDFULL;  
inline constexpr uint64_t GET_GAMEPLAY_CAM_ROT               = 0xA7D6A859FDAD2D4AULL;  
inline constexpr uint64_t GET_GAMEPLAY_CAM_FOV               = 0x311391AF095691A5ULL;  
inline constexpr uint64_t CREATE_CAMERA                      = 0x15B993B9A8320786ULL;  
inline constexpr uint64_t CREATE_CAMERA_WITH_PARAMS          = 0xD81D29F467466460ULL;  
inline constexpr uint64_t SET_CAM_ACTIVE                     = 0x9EC7FF3778D6A435ULL;  
inline constexpr uint64_t SET_CAM_COORD                      = 0x611B6219061182BEULL;  
inline constexpr uint64_t SET_CAM_ROT                        = 0xF52878E69C20597EULL;  
inline constexpr uint64_t SET_CAM_FOV                        = 0x77262BD6D89991A6ULL;  
inline constexpr uint64_t SET_CAM_NEAR_CLIP                  = 0x8D59EC9B56DBFD7DULL;  
inline constexpr uint64_t SET_CAM_MOTION_BLUR_STRENGTH       = 0x9BE7E061BA0276ECULL;  
inline constexpr uint64_t RENDER_SCRIPT_CAMS                 = 0x1B6BD1B0CCD7EE98ULL;  
inline constexpr uint64_t DESTROY_CAM                        = 0x2802AEBAB1981F49ULL;  
inline constexpr uint64_t DOES_CAM_EXIST                     = 0x89B028FBEAC52BA8ULL;  
inline constexpr uint64_t SET_GAMEPLAY_CAM_SHAKE_AMPLITUDE   = 0x3B5BB7C7A8F1CA0AULL;  
inline constexpr uint64_t START_EXPENSIVE_SYNC_LOS_PROBE     = 0x5CE1AA79C886F927ULL;  
inline constexpr uint64_t GET_SHAPE_TEST_RESULT              = 0xAEF704E212175383ULL;  
inline constexpr uint64_t GET_CLOCK_HOURS                    = 0x3D4E6E6637D30DF7ULL;  
inline constexpr uint64_t GET_CLOCK_MINUTES                  = 0x47DC2440B1E9DDCEULL;  
inline constexpr uint64_t SET_CLOCK_TIME                     = 0x04D21127C5AD3A60ULL;  
inline constexpr uint64_t PAUSE_CLOCK                        = 0x6D40C881B2E5A6F3ULL;  
inline constexpr uint64_t IS_CLOCK_PAUSED                    = 0xE140157F368C1995ULL;  
inline constexpr uint64_t GET_MS_PER_GAME_MINUTE             = 0x9AFE13AD1B3472EDULL;  
inline constexpr uint64_t SET_MS_PER_GAME_MINUTE             = 0xB7253097FB1124C7ULL;  
inline constexpr uint64_t GET_CURR_WEATHER_STATE             = 0xCBD0EB0DF539864DULL;  
inline constexpr uint64_t SET_CURR_WEATHER_STATE             = 0x5E2192A205C1C357ULL;  
inline constexpr uint64_t SET_WEATHER_TYPE_FROZEN            = 0x247EEB5028B53208ULL;  
inline constexpr uint64_t GET_WEATHER_TYPE_FROZEN            = 0x538F38AD956F1774ULL;  
inline constexpr uint64_t FORCE_LIGHTNING_FLASH              = 0xAEF05F7FC9624A4DULL;  
inline constexpr uint64_t SET_WETNESS_OVERRIDE               = 0xA0A82DD5D52BBF6EULL;  
inline constexpr uint64_t CLEAR_WETNESS_OVERRIDE             = 0xA117AF47CF2C2E11ULL;  
inline constexpr uint64_t SET_WIND_SPEED                     = 0x23FB56602FF3D27DULL;  
inline constexpr uint64_t SET_TIME_SCALE                     = 0xAF7AB7A9697D509FULL;  
inline constexpr uint64_t SET_GAME_PAUSED                    = 0xD74E21B50513F772ULL;  
inline constexpr uint64_t CLEAR_AREA                         = 0x15882A4EC477D569ULL;  
inline constexpr uint64_t CLEAR_AREA_OF_PEDS                 = 0x13EF4B1E67AE2185ULL;  
inline constexpr uint64_t DISABLE_FAR_ARTIFICIAL_LIGHTS      = 0x953D811632D7B1D0ULL;  
inline constexpr uint64_t CLEAR_TIMECYCLE_MODIFIER           = 0x29CB6E04F1C0B50DULL;  
inline constexpr uint64_t SET_TIMECYCLE_MODIFIER_STRENGTH    = 0x3AB3C0C80248B363ULL;  
inline constexpr uint64_t SET_TIMECYCLE_MODIFIER_BY_HASH     = 0xDF6B189FEBC2F881ULL;  
inline constexpr uint64_t SET_TRANSITION_OUT_OF_TIMECYCLE    = 0xDF26AA2B44938F80ULL;  
inline constexpr uint64_t SET_NIGHTVISION                    = 0x2F40D851A5AE175EULL;  
inline constexpr uint64_t GET_USINGNIGHTVISION               = 0x52ABE06D336CE110ULL;  
inline constexpr uint64_t SET_THERMAL_VISION_ACTIVE          = 0xC9A1158E603136A2ULL;  
inline constexpr uint64_t PLAY_ANIMPOSTFX_STACKHASH          = 0x4750A74C6472A2B3ULL;  
inline constexpr uint64_t STOP_ANIMPOSTFX_STACKHASH          = 0x0A91EC79125A3413ULL;  
inline constexpr uint64_t IS_ANIMPOSTFX_STACKHASH_PLAYING    = 0x651F95D81107C58AULL;  
inline constexpr uint64_t ANIMPOSTFX_STOP_ALL                = 0xB39B02DE99A9F5F2ULL;  
inline constexpr uint64_t ANIMPOSTFX_SUSPEND_UPDATES         = 0x36A2FD5E51462329ULL;  
inline constexpr uint64_t SET_HUD_ENABLED                    = 0xE51744387071BD00ULL;  
inline constexpr uint64_t SET_SHOW_MINIMAP_OVERRIDE          = 0xA1EA197B49682366ULL;  
inline constexpr uint64_t SKIP_RADIO_FORWARD                 = 0x71D163DA92244226ULL;  
inline constexpr uint64_t CHANGE_ENTITY_RADIO_STATION        = 0xBB4785FF35F169D8ULL;  
inline constexpr uint64_t GET_PLAYER_RADIO_STATION_HASH      = 0x0329D4DB2FC4C2D5ULL;  
inline constexpr uint64_t GET_NUM_UNLOCKED_RADIO_STATIONS    = 0xAF1FE2180E9DF134ULL;  
inline constexpr uint64_t GET_RADIO_STATION_NAME             = 0xFB9357464D7135EAULL;  
inline constexpr uint64_t TURN_ENTITY_RADIO_OFF              = 0xE762788D92177600ULL;  

inline constexpr uint64_t SET_VEHICLE_DENSITY_MULT_FRAME     = 0x03D84ECC9F9C8B14ULL;  
inline constexpr uint64_t SET_RANDOM_VEH_DENSITY_MULT_FRAME  = 0x6F1E15F3E06E2BBBULL;  
inline constexpr uint64_t SET_PARKED_VEH_DENSITY_MULT_FRAME  = 0xC729E2B501205689ULL;  
inline constexpr uint64_t SET_VEHICLE_DENSITY_ON_ROADS_FRAME = 0x48E24B3273B0167DULL;  
inline constexpr uint64_t SET_VEHICLE_DENSITY_MULTIPLIER_CAP = 0x5500241FDEFFE663ULL;  
inline constexpr uint64_t SET_PED_DENSITY_MULT_FRAME         = 0x20E10293D13ADD21ULL;  
inline constexpr uint64_t SET_SCENARIO_PED_DENSITY_FRAME     = 0x5E3FC76785AA9EBCULL;  
inline constexpr uint64_t SET_WANDERING_PED_DENSITY_FRAME    = 0x1DF591DA54F2AAC0ULL;  
inline constexpr uint64_t DISABLE_AMBIENT_ROAD_POPULATION    = 0x577DA37A39233D5CULL;  
inline constexpr uint64_t ENABLE_AMBIENT_ROAD_POPULATION     = 0x1ADD715E436F420BULL;  
inline constexpr uint64_t CLEAR_AMBIENT_ROAD_POPULATION      = 0xAA022C2DAAC91D0EULL;  
inline constexpr uint64_t CLEAR_AMBIENT_VEHICLE_POPULATION   = 0xDDC1721536129101ULL;  
inline constexpr uint64_t CLEAR_ALL_PED_POPULATION           = 0x61911F28A157AEF7ULL;  
inline constexpr uint64_t INSTANTLY_FILL_VEHICLE_POPULATION  = 0xCFD94ED0E00FF24BULL;  
inline constexpr uint64_t INSTANTLY_FILL_PED_POPULATION      = 0xF06B837EB8A6338CULL;  
inline constexpr uint64_t SET_RANDOM_BOATS                   = 0xB1C924780BB2BB92ULL;  
inline constexpr uint64_t SET_RANDOM_TRAINS                  = 0x817D5675EEA93911ULL;  
inline constexpr uint64_t SET_CREATE_RANDOM_COPS             = 0xFDB2AC92EFD1974DULL;  

inline constexpr uint64_t OVERRIDE_OCEAN_BEAUFORT_SCALE      = 0x077EC09603F21411ULL;  
inline constexpr uint64_t GET_WATER_HEIGHT                   = 0xD77EC09603574DC0ULL;  
inline constexpr uint64_t SET_GLOBAL_WATER_HEIGHT_OFFSET     = 0x0E6AB09603F21411ULL;  
inline constexpr uint64_t GET_WATER_HEIGHT_NO_WAVES          = 0x5D9D3FC0230C96F5ULL;  
inline constexpr uint64_t TEST_VERTICAL_PROBE_ALL_WATER      = 0xE1CEBD1DD4CBAE05ULL;  
inline constexpr uint64_t SET_CALMED_WAVE_HEIGHT_SCALER      = 0x72311B09CC69CACFULL;  
inline constexpr uint64_t SET_WATER_GRID_CENTRE_COORDS       = 0x0FFFC09603F21411ULL;  
inline constexpr uint64_t SET_WATER_GRID_CENTRE_ENTITY       = 0x0FFFD09603F21411ULL;  
inline constexpr uint64_t RESET_WATER_GRID_CENTRE            = 0x0FFFB09603F21411ULL;  
inline constexpr uint64_t CLEAR_WATER_EFFECT_AREAS           = 0x0FFFA09603F21411ULL;  
inline constexpr uint64_t ADD_FISHING_HOTSPOT                = 0x0DFE90FD03F21411ULL;  
inline constexpr uint64_t REMOVE_FISHING_HOTSPOT             = 0x0DFE70EE03F21411ULL;  
inline constexpr uint64_t RESET_FISHING_HOTSPOTS             = 0x0E67C0FE03F21411ULL;  

inline constexpr uint64_t MAP_SET_CURRENT_MAP_ZONE           = 0x439336FF59A81362ULL;  
inline constexpr uint64_t MAP_RESET_MINIMAP_CURRENT_ZONE     = 0xA880E58B7A250B3FULL;  
inline constexpr uint64_t MAP_SET_PAUSEMAP_ZONE_OVERRIDE     = 0x93987664031AED3FULL;  
inline constexpr uint64_t TRY_GET_LOCATION_ZONE_CATEGORY     = 0xCD925ECB4523357FULL;  
inline constexpr uint64_t TRY_GET_LOCATION_ZONE_FLAGS        = 0x0272DACEE5EA99ADULL;  
inline constexpr uint64_t PATH_GET_STREET_NAME_AT_COORD      = 0x4B3E1B3FD14BEF8DULL;  
inline constexpr uint64_t PATH_GET_CLOSEST_VEH_NODE_HEADING  = 0x34DBCCABDC3002B3ULL;  
inline constexpr uint64_t PATH_GET_NTH_CLOSEST_NODE_ID_HDG   = 0x58088992BEEB1557ULL;  
inline constexpr uint64_t PATH_GET_SAFE_COORD_FOR_PED        = 0x75BE663549E37178ULL;  
inline constexpr uint64_t PATH_GET_RANDOM_VEHICLE_NODE       = 0xBF48C5826C1F247BULL;  
inline constexpr uint64_t PATH_IS_POINT_ON_ROAD              = 0x03AC94F6EDA40B54ULL;  
inline constexpr uint64_t PATH_IS_VEHICLE_NODE_ID_VALID      = 0x0B0F4C34A7D65FD5ULL;  
inline constexpr uint64_t PATH_GET_ROAD_NODE_SPEED_LIMIT     = 0x59394921903842F9ULL;  
inline constexpr uint64_t PATH_GET_APPROX_HEIGHT_FOR_POINT   = 0x12754704D63DB404ULL;  

}  

namespace ped_config_flag {
inline constexpr int32_t DISABLE_EXIT_THROUGH_WINDSCREEN       = 6;    
inline constexpr int32_t DONT_INFLUENCE_WANTED_LEVEL           = 7;    
inline constexpr int32_t KEEP_RELATIONSHIP_GROUP_AFTER_CLEANUP = 31;   
inline constexpr int32_t CAN_ATTACK_FRIENDLY                   = 33;   
inline constexpr int32_t DONT_ENTER_VEHICLES_IN_PLAYERS_GROUP  = 41;   
inline constexpr int32_t LAW_WILL_ONLY_ATTACK_IF_WANTED        = 50;   
inline constexpr int32_t DISABLE_EXPLOSION_REACTIONS           = 59;   
inline constexpr int32_t PREVENT_AUTO_SHUFFLE_TO_DRIVERS_SEAT  = 51;   
inline constexpr int32_t NO_CRITICAL_HITS                      = 209;  
inline constexpr int32_t DROWNS_IN_WATER                       = 211;  
inline constexpr int32_t NEVER_LEAVES_GROUP                    = 222;  
inline constexpr int32_t INFINITE_STAMINA                      = 540;  
}  

namespace blip_const {
inline constexpr uint32_t STYLE_DEBUG_PINK = 0x9A7FB0BFu;  
inline constexpr uint32_t COLOR_WHITE      = 0x41DD2EAFu;  
inline constexpr uint32_t COLOR_YELLOW     = 0x96085F9Cu;  
inline constexpr uint32_t COLOR_RED        = 0x333FC632u;  
}  

[[nodiscard]] constexpr uint32_t joaat32(std::string_view text) noexcept {
    uint32_t h = 0u;
    for (unsigned char ch : text) {
        if (ch >= 'A' && ch <= 'Z') {
            ch = static_cast<unsigned char>(ch + ('a' - 'A'));
        }
        h += ch;
        h += (h << 10);
        h ^= (h >> 6);
    }
    h += (h << 3);
    h ^= (h >> 11);
    h += (h << 15);
    return h;
}

[[nodiscard]] inline uint64_t model_hash64(std::string_view text) noexcept {
    constexpr uint64_t c1 = 0x87c37b91114253d5ULL;
    constexpr uint64_t c2 = 0x4cf5ad432745937fULL;

    auto rotl64 = [](uint64_t x, int8_t r) noexcept -> uint64_t {
        return (x << r) | (x >> (64 - r));
    };
    auto fmix64 = [](uint64_t k) noexcept -> uint64_t {
        k ^= k >> 33;
        k *= 0xff51afd7ed558ccdULL;
        k ^= k >> 33;
        k *= 0xc4ceb9fe1a85ec53ULL;
        k ^= k >> 33;
        return k;
    };
    auto lower_byte = [&](size_t idx) noexcept -> uint8_t {
        unsigned char c = static_cast<unsigned char>(text[idx]);
        if (c >= 'A' && c <= 'Z') {
            c = static_cast<unsigned char>(c + ('a' - 'A'));
        }
        return static_cast<uint8_t>(c);
    };

    const size_t len = text.size();
    const size_t nblocks = len / 16u;
    uint64_t h1 = 0u;
    uint64_t h2 = 0u;

    for (size_t i = 0u; i < nblocks; ++i) {
        uint64_t k1 = 0u;
        uint64_t k2 = 0u;
        for (size_t b = 0u; b < 8u; ++b) {
            k1 |= static_cast<uint64_t>(lower_byte(i * 16u + b)) << (b * 8u);
            k2 |= static_cast<uint64_t>(lower_byte(i * 16u + 8u + b)) << (b * 8u);
        }
        k1 *= c1; k1 = rotl64(k1, 31); k1 *= c2; h1 ^= k1;
        h1 = rotl64(h1, 27); h1 += h2; h1 = h1 * 5u + 0x52dce729u;
        k2 *= c2; k2 = rotl64(k2, 33); k2 *= c1; h2 ^= k2;
        h2 = rotl64(h2, 31); h2 += h1; h2 = h2 * 5u + 0x38495ab5u;
    }

    const size_t tail = nblocks * 16u;
    uint64_t k1 = 0u;
    uint64_t k2 = 0u;
    switch (len & 15u) {
        case 15: k2 ^= static_cast<uint64_t>(lower_byte(tail + 14)) << 48; [[fallthrough]];
        case 14: k2 ^= static_cast<uint64_t>(lower_byte(tail + 13)) << 40; [[fallthrough]];
        case 13: k2 ^= static_cast<uint64_t>(lower_byte(tail + 12)) << 32; [[fallthrough]];
        case 12: k2 ^= static_cast<uint64_t>(lower_byte(tail + 11)) << 24; [[fallthrough]];
        case 11: k2 ^= static_cast<uint64_t>(lower_byte(tail + 10)) << 16; [[fallthrough]];
        case 10: k2 ^= static_cast<uint64_t>(lower_byte(tail + 9))  << 8;  [[fallthrough]];
        case 9:  k2 ^= static_cast<uint64_t>(lower_byte(tail + 8))  << 0;
                 k2 *= c2; k2 = rotl64(k2, 33); k2 *= c1; h2 ^= k2;        [[fallthrough]];
        case 8:  k1 ^= static_cast<uint64_t>(lower_byte(tail + 7))  << 56; [[fallthrough]];
        case 7:  k1 ^= static_cast<uint64_t>(lower_byte(tail + 6))  << 48; [[fallthrough]];
        case 6:  k1 ^= static_cast<uint64_t>(lower_byte(tail + 5))  << 40; [[fallthrough]];
        case 5:  k1 ^= static_cast<uint64_t>(lower_byte(tail + 4))  << 32; [[fallthrough]];
        case 4:  k1 ^= static_cast<uint64_t>(lower_byte(tail + 3))  << 24; [[fallthrough]];
        case 3:  k1 ^= static_cast<uint64_t>(lower_byte(tail + 2))  << 16; [[fallthrough]];
        case 2:  k1 ^= static_cast<uint64_t>(lower_byte(tail + 1))  << 8;  [[fallthrough]];
        case 1:  k1 ^= static_cast<uint64_t>(lower_byte(tail + 0))  << 0;
                 k1 *= c1; k1 = rotl64(k1, 31); k1 *= c2; h1 ^= k1;
                 break;
        default: break;
    }

    h1 ^= static_cast<uint64_t>(len);
    h2 ^= static_cast<uint64_t>(len);
    h1 += h2;
    h2 += h1;
    h1 = fmix64(h1);
    h2 = fmix64(h2);
    h1 += h2;
    return h1;
}

struct alignas(16) AlignedVec3 {
    float x = 0.0f;
    float y = 0.0f;
    float z = 0.0f;
    float w = 0.0f;

    [[nodiscard]] vise::Vec3 to_vec3() const noexcept { return {x, y, z}; }
};
static_assert(alignof(AlignedVec3) == 16 && sizeof(AlignedVec3) == 16,
              "AlignedVec3 must be 16-byte aligned for native vmovaps out-pointers");

struct alignas(16) AlignedHandle {
    uint64_t lo = 0u;
    uint64_t hi = 0u;

    AlignedHandle() = default;
    explicit AlignedHandle(vise::NativeHandle h) noexcept : lo(h.lo), hi(h.hi) {}
    [[nodiscard]] vise::NativeHandle to_handle() const noexcept { return {lo, hi}; }
};
static_assert(alignof(AlignedHandle) == 16 && sizeof(AlignedHandle) == 16,
              "AlignedHandle must be 16-byte aligned for 16B DELETE_PED zeroing");

class Invoker {
public:
    void bind(const vise_host_api_v1* host) noexcept {
        host_ = host;
    }

    [[nodiscard]] bool ready() const noexcept {
        return host_ != nullptr && vise::Host(host_).has_natives();
    }

    template <typename T>
    static void push_arg(vise::NativeCall& call, const T& value) noexcept {
        using V = std::decay_t<T>;
        if constexpr (std::is_same_v<V, vise::NativeHandle>) {
            call.push_handle(value);
        } else if constexpr (std::is_same_v<V, vise::Vec3>) {
            call.push_vec3(value);
        } else if constexpr (std::is_same_v<V, bool>) {
            call.push_bool(value);
        } else if constexpr (std::is_same_v<V, float>) {
            call.push_f32(value);
        } else if constexpr (std::is_same_v<V, int32_t>) {
            call.push_i32(value);
        } else if constexpr (std::is_same_v<V, uint32_t>) {
            call.push_u32(value);
        } else if constexpr (std::is_same_v<V, uint64_t>) {
            call.push_u64(value);
        } else if constexpr (std::is_pointer_v<V>) {
            call.push_u64(static_cast<uint64_t>(reinterpret_cast<uintptr_t>(value)));
        } else {
            static_assert(!sizeof(V), "Unsupported native argument type");
        }
    }

    template <typename Ret, typename... Args>
    Ret call(uint64_t native_hash, const Args&... args) const noexcept {
        if (!ready()) {
            if constexpr (!std::is_void_v<Ret>) {
                return Ret{};
            } else {
                return;
            }
        }
        vise::NativeCall nc{};
        (push_arg(nc, args), ...);
        if (vise::Host(host_).invoke_native(native_hash, nc) != VISE_OK) {
            if constexpr (!std::is_void_v<Ret>) {
                return Ret{};
            } else {
                return;
            }
        }
        if constexpr (std::is_void_v<Ret>) {
            return;
        } else if constexpr (std::is_same_v<Ret, bool>) {
            return nc.return_bool();
        } else if constexpr (std::is_same_v<Ret, int32_t>) {
            return nc.return_i32();
        } else if constexpr (std::is_same_v<Ret, uint32_t>) {
            return static_cast<uint32_t>(nc.return_u64());
        } else if constexpr (std::is_same_v<Ret, int64_t>) {
            return static_cast<int64_t>(nc.return_u64());
        } else if constexpr (std::is_same_v<Ret, uint64_t>) {
            return nc.return_u64();
        } else if constexpr (std::is_same_v<Ret, float>) {
            return nc.return_f32();
        } else if constexpr (std::is_same_v<Ret, vise::NativeHandle>) {
            return nc.return_handle();
        } else if constexpr (std::is_same_v<Ret, vise::Vec3>) {
            return nc.return_vec3();
        } else {
            static_assert(!sizeof(Ret), "Unsupported native return type");
        }
    }

    bool call_raw(uint64_t native_hash, vise::NativeCall& nc) const noexcept {
        if (!ready()) {
            return false;
        }
        return vise::Host(host_).invoke_native(native_hash, nc) == VISE_OK;
    }

private:
    const vise_host_api_v1* host_ = nullptr;
};


[[nodiscard]] constexpr bool is_valid_outfit_collection(uint32_t coll) noexcept {
    return (coll & 0xFFFFu) != 0xFFFFu;
}

[[nodiscard]] constexpr uint64_t pack_outfit_item_pair(uint32_t item_or_kit_hash,
                                                       uint32_t variant_hash = 0u) noexcept {
    return (static_cast<uint64_t>(variant_hash) << 32u) | static_cast<uint64_t>(item_or_kit_hash);
}

[[nodiscard]] inline uint64_t create_object_async(const Invoker& inv,
                                                  uint64_t model_hash64,
                                                  vise::Vec3 pos,
                                                  bool force_object = false,
                                                  uint32_t flags = 0u) noexcept {
    return inv.call<uint64_t>(
        hash::CREATE_OBJECT,
        model_hash64,
        pos,
        false,                   
        false,                   
        uint64_t{0},             
        force_object,            
        flags,                   
        uint64_t{0},             
        static_cast<int32_t>(0)  
    );
}

[[nodiscard]] inline uint64_t create_object_no_offset_async(const Invoker& inv,
                                                            uint64_t model_hash64,
                                                            vise::Vec3 pos,
                                                            bool dynamic = false,
                                                            bool force_object = false,
                                                            uint32_t flags = 0u) noexcept {
    return inv.call<uint64_t>(
        hash::CREATE_OBJECT_NO_OFFSET,
        model_hash64,
        pos,
        false,                   
        false,                   
        uint64_t{0},             
        dynamic,                 
        force_object,            
        flags,                   
        uint64_t{0},             
        static_cast<int32_t>(0)  
    );
}

[[nodiscard]] inline vise::NativeHandle get_closest_object_of_type(const Invoker& inv,
                                                                   vise::Vec3 pos,
                                                                   float radius,
                                                                   uint64_t model_hash64,
                                                                   bool is_mission = false) noexcept {
    return inv.call<vise::NativeHandle>(
        hash::GET_CLOSEST_OBJECT_OF_TYPE,
        pos,
        radius,
        model_hash64,
        uint64_t{0},  
        is_mission);
}

inline void delete_object_safe(const Invoker& inv, vise::NativeHandle object_handle) noexcept {
    if (!object_handle.valid()) {
        return;
    }
    AlignedHandle aligned(object_handle);
    inv.call<void>(hash::DELETE_OBJECT, &aligned);
}

inline void delete_ped_safe(const Invoker& inv, vise::NativeHandle ped_handle) noexcept {
    if (!ped_handle.valid()) {
        return;
    }
    AlignedHandle aligned(ped_handle);
    inv.call<void>(hash::DELETE_PED, &aligned);
}

inline void delete_vehicle_safe(const Invoker& inv, vise::NativeHandle vehicle_handle) noexcept {
    if (!vehicle_handle.valid()) {
        return;
    }
    AlignedHandle aligned(vehicle_handle);
    inv.call<void>(hash::DELETE_VEHICLE, &aligned);
}

inline void delete_entity_safe(const Invoker& inv, vise::NativeHandle entity_handle) noexcept {
    if (!entity_handle.valid()) {
        return;
    }
    AlignedHandle aligned(entity_handle);
    inv.call<void>(hash::DELETE_ENTITY, &aligned);
}

inline void attach_entity_to_entity_rad(const Invoker& inv,
                                        vise::NativeHandle entity1,
                                        vise::NativeHandle entity2,
                                        int32_t bone_index,
                                        vise::Vec3 pos_offset,
                                        vise::Vec3 rot_offset_rad,
                                        bool soft_pinning = false,
                                        bool collision = false,
                                        bool is_ped = false,
                                        int32_t rot_order = 2) noexcept {
    inv.call<void>(
        hash::ATTACH_ENTITY_TO_ENTITY,
        entity1,
        entity2,
        bone_index,
        pos_offset,
        rot_offset_rad,
        false,         
        soft_pinning,  
        collision,     
        is_ped,        
        rot_order);    
}

inline void knock_off_ped_prop_safe(const Invoker& inv,
                                    vise::NativeHandle ped,
                                    bool hat,
                                    bool glasses,
                                    bool helmet) noexcept {
    inv.call<void>(
        hash::KNOCK_OFF_PED_PROP,
        ped,
        uint64_t{0},  
        hat,
        glasses,
        helmet);
}

[[nodiscard]] inline uint32_t get_default_outfit_collection_for_perschar(const Invoker& inv,
                                                                         uint32_t perschar_hash,
                                                                         uint32_t sub_key = 0u,
                                                                         uint32_t* out_ctx = nullptr) noexcept {
    uint32_t local_ctx = 0u;
    uint32_t* ctx_ptr = (out_ctx != nullptr) ? out_ctx : &local_ctx;
    return inv.call<uint32_t>(hash::GET_DEFAULT_OUTFIT_COLL_PERSCHAR, perschar_hash, sub_key, ctx_ptr);
}

[[nodiscard]] inline int32_t add_blip_for_coords(const Invoker& inv,
                                                 vise::Vec3 pos,
                                                 uint32_t style_hash = blip_const::STYLE_DEBUG_PINK) noexcept {
    if (!inv.ready()) {
        return 0;
    }
    return inv.call<int32_t>(hash::BLIP_ADD_FOR_COORDS, style_hash, pos);
}

[[nodiscard]] inline int32_t add_blip_for_entity(const Invoker& inv,
                                                 vise::NativeHandle entity,
                                                 uint32_t style_hash = blip_const::STYLE_DEBUG_PINK) noexcept {
    if (!inv.ready() || !entity.valid()) {
        return 0;
    }
    return inv.call<int32_t>(
        hash::BLIP_ADD_FOR_ENTITY,
        style_hash,
        entity,
        static_cast<int32_t>(0),
        static_cast<int32_t>(0),
        vise::Vec3{0.0f, 0.0f, 0.0f},
        false);
}

inline void remove_blip_safe(const Invoker& inv, int32_t& blip_handle) noexcept {
    if (blip_handle == 0) {
        return;
    }
    if (inv.ready() && inv.call<bool>(hash::DOES_BLIP_EXIST, blip_handle)) {
        inv.call<void>(hash::REMOVE_BLIP, &blip_handle);
    }
    blip_handle = 0;
}

}  
