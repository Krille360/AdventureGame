#!/usr/bin/env python3
"""Writes engine/src/gl/vulkan/sys.rs: the part of Vulkan the game uses, taken from Khronos' own header.

    python3 tools/vulkan.py [/usr/include/vulkan/vulkan_core.h]

What is wanted is listed here. Run it again when something is added to a list. The header is only needed for that."""
import re, sys
H = open(sys.argv[1] if len(sys.argv) > 1 else '/usr/include/vulkan/vulkan_core.h').read()
STRUCTS = '''ApplicationInfo InstanceCreateInfo DeviceQueueCreateInfo DeviceCreateInfo PhysicalDeviceVulkan13Features PhysicalDeviceFeatures2
PhysicalDeviceFeatures PhysicalDeviceLimits PhysicalDeviceSparseProperties PhysicalDeviceProperties QueueFamilyProperties MemoryType MemoryHeap
PhysicalDeviceMemoryProperties ExtensionProperties LayerProperties MemoryRequirements MemoryAllocateInfo BufferCreateInfo ImageCreateInfo ImageViewCreateInfo
ComponentMapping ImageSubresourceRange ImageSubresourceLayers SamplerCreateInfo Extent2D Extent3D Offset2D Offset3D Rect2D Viewport SurfaceCapabilitiesKHR SurfaceFormatKHR
SwapchainCreateInfoKHR PresentInfoKHR SubmitInfo FenceCreateInfo SemaphoreCreateInfo CommandPoolCreateInfo CommandBufferAllocateInfo CommandBufferBeginInfo
ImageMemoryBarrier BufferMemoryBarrier MemoryBarrier BufferCopy BufferImageCopy ImageBlit ShaderModuleCreateInfo SpecializationMapEntry SpecializationInfo
PipelineShaderStageCreateInfo VertexInputBindingDescription VertexInputAttributeDescription PipelineVertexInputStateCreateInfo
PipelineInputAssemblyStateCreateInfo PipelineTessellationStateCreateInfo PipelineViewportStateCreateInfo PipelineRasterizationStateCreateInfo
PipelineMultisampleStateCreateInfo StencilOpState PipelineDepthStencilStateCreateInfo PipelineColorBlendAttachmentState
PipelineColorBlendStateCreateInfo PipelineDynamicStateCreateInfo GraphicsPipelineCreateInfo PipelineRenderingCreateInfo PipelineCacheCreateInfo
RenderingAttachmentInfo RenderingInfo DescriptorSetLayoutBinding DescriptorSetLayoutCreateInfo PushConstantRange PipelineLayoutCreateInfo
DescriptorPoolSize DescriptorPoolCreateInfo DescriptorSetAllocateInfo DescriptorImageInfo DescriptorBufferInfo WriteDescriptorSet
ClearDepthStencilValue ClearAttachment ClearRect DebugUtilsMessengerCreateInfoEXT QueryPoolCreateInfo PhysicalDeviceMemoryProperties2
PhysicalDeviceMemoryBudgetPropertiesEXT PhysicalDeviceFaultFeaturesEXT DeviceFaultCountsEXT DeviceFaultInfoEXT DeviceFaultAddressInfoEXT
DeviceFaultVendorInfoEXT CheckpointDataNV'''.split()
GLOBAL = 'CreateInstance EnumerateInstanceLayerProperties EnumerateInstanceVersion'.split()
INSTANCE = '''DestroyInstance EnumeratePhysicalDevices GetPhysicalDeviceProperties GetPhysicalDeviceQueueFamilyProperties GetPhysicalDeviceMemoryProperties
GetPhysicalDeviceFeatures2 EnumerateDeviceExtensionProperties CreateDevice GetDeviceProcAddr GetPhysicalDeviceSurfaceSupportKHR
GetPhysicalDeviceSurfaceCapabilitiesKHR GetPhysicalDeviceSurfaceFormatsKHR GetPhysicalDeviceSurfacePresentModesKHR DestroySurfaceKHR GetPhysicalDeviceMemoryProperties2'''.split()
DEVICE = '''DestroyDevice GetDeviceQueue DeviceWaitIdle QueueSubmit CreateFence WaitForFences ResetFences CreateSemaphore DestroySemaphore
CreateCommandPool ResetCommandPool AllocateCommandBuffers BeginCommandBuffer EndCommandBuffer AllocateMemory FreeMemory MapMemory
CreateBuffer DestroyBuffer GetBufferMemoryRequirements BindBufferMemory CreateImage DestroyImage GetImageMemoryRequirements BindImageMemory
CreateImageView DestroyImageView CreateSampler CreateShaderModule DestroyShaderModule CreatePipelineCache GetPipelineCacheData CreateGraphicsPipelines
DestroyPipeline CreatePipelineLayout CreateDescriptorSetLayout CreateDescriptorPool ResetDescriptorPool AllocateDescriptorSets UpdateDescriptorSets
CreateSwapchainKHR DestroySwapchainKHR GetSwapchainImagesKHR AcquireNextImageKHR QueuePresentKHR
CmdPipelineBarrier CmdCopyBuffer CmdCopyBufferToImage CmdCopyImageToBuffer CmdBlitImage CmdBeginRendering CmdEndRendering CmdClearAttachments
CmdBindPipeline CmdBindDescriptorSets CmdBindVertexBuffers CmdBindIndexBuffer CmdDrawIndexed CmdSetViewport CmdSetScissor CmdSetDepthBias
CmdSetCullMode CmdSetFrontFace CmdSetDepthTestEnable CmdSetDepthWriteEnable CmdSetDepthCompareOp CmdSetDepthBiasEnable
CreateQueryPool GetQueryPoolResults CmdResetQueryPool CmdWriteTimestamp'''.split()
# what not every driver has, and the game manages without
FAULT = ['GetDeviceFaultInfoEXT']
TRAIL = ['CmdSetCheckpointNV', 'GetQueueCheckpointDataNV']
CONST = '''FORMAT_UNDEFINED FORMAT_R8_UNORM FORMAT_R8G8B8A8_UNORM FORMAT_R8G8B8A8_SNORM FORMAT_R8G8B8A8_UINT FORMAT_B8G8R8A8_UNORM FORMAT_R16G16_SNORM
FORMAT_R16G16B16A16_SFLOAT FORMAT_R32_SFLOAT FORMAT_R32G32_SFLOAT FORMAT_R32G32B32_SFLOAT FORMAT_R32G32B32A32_SFLOAT FORMAT_D32_SFLOAT
IMAGE_LAYOUT_UNDEFINED IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL
IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL IMAGE_LAYOUT_PRESENT_SRC_KHR
IMAGE_USAGE_TRANSFER_SRC_BIT IMAGE_USAGE_TRANSFER_DST_BIT IMAGE_USAGE_SAMPLED_BIT IMAGE_USAGE_COLOR_ATTACHMENT_BIT IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT
IMAGE_ASPECT_COLOR_BIT IMAGE_ASPECT_DEPTH_BIT IMAGE_TYPE_2D IMAGE_VIEW_TYPE_2D
BUFFER_USAGE_TRANSFER_SRC_BIT BUFFER_USAGE_TRANSFER_DST_BIT BUFFER_USAGE_UNIFORM_BUFFER_BIT BUFFER_USAGE_INDEX_BUFFER_BIT BUFFER_USAGE_VERTEX_BUFFER_BIT
MEMORY_PROPERTY_DEVICE_LOCAL_BIT MEMORY_PROPERTY_HOST_VISIBLE_BIT MEMORY_PROPERTY_HOST_COHERENT_BIT MEMORY_PROPERTY_HOST_CACHED_BIT
QUEUE_GRAPHICS_BIT PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU PHYSICAL_DEVICE_TYPE_DISCRETE_GPU PHYSICAL_DEVICE_TYPE_CPU
PRESENT_MODE_IMMEDIATE_KHR PRESENT_MODE_MAILBOX_KHR PRESENT_MODE_FIFO_KHR COLOR_SPACE_SRGB_NONLINEAR_KHR COMPOSITE_ALPHA_OPAQUE_BIT_KHR
PIPELINE_STAGE_TOP_OF_PIPE_BIT PIPELINE_STAGE_VERTEX_INPUT_BIT PIPELINE_STAGE_VERTEX_SHADER_BIT PIPELINE_STAGE_FRAGMENT_SHADER_BIT
PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT PIPELINE_STAGE_TRANSFER_BIT
PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT PIPELINE_STAGE_HOST_BIT PIPELINE_STAGE_ALL_COMMANDS_BIT
ACCESS_INDEX_READ_BIT ACCESS_VERTEX_ATTRIBUTE_READ_BIT ACCESS_SHADER_READ_BIT ACCESS_COLOR_ATTACHMENT_READ_BIT ACCESS_COLOR_ATTACHMENT_WRITE_BIT
ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT ACCESS_TRANSFER_READ_BIT ACCESS_TRANSFER_WRITE_BIT ACCESS_HOST_READ_BIT
DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC SHADER_STAGE_VERTEX_BIT SHADER_STAGE_FRAGMENT_BIT
FILTER_NEAREST FILTER_LINEAR SAMPLER_MIPMAP_MODE_NEAREST SAMPLER_MIPMAP_MODE_LINEAR SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE
COMPARE_OP_LESS_OR_EQUAL COMPARE_OP_ALWAYS CULL_MODE_NONE CULL_MODE_BACK_BIT FRONT_FACE_COUNTER_CLOCKWISE FRONT_FACE_CLOCKWISE
BLEND_FACTOR_ZERO BLEND_FACTOR_ONE BLEND_FACTOR_SRC_ALPHA BLEND_FACTOR_ONE_MINUS_SRC_ALPHA
DYNAMIC_STATE_VIEWPORT DYNAMIC_STATE_SCISSOR DYNAMIC_STATE_DEPTH_BIAS DYNAMIC_STATE_CULL_MODE DYNAMIC_STATE_FRONT_FACE DYNAMIC_STATE_DEPTH_TEST_ENABLE
DYNAMIC_STATE_DEPTH_WRITE_ENABLE DYNAMIC_STATE_DEPTH_COMPARE_OP DYNAMIC_STATE_DEPTH_BIAS_ENABLE
ATTACHMENT_LOAD_OP_LOAD ATTACHMENT_LOAD_OP_CLEAR ATTACHMENT_LOAD_OP_DONT_CARE ATTACHMENT_STORE_OP_STORE
PRIMITIVE_TOPOLOGY_TRIANGLE_LIST VERTEX_INPUT_RATE_VERTEX VERTEX_INPUT_RATE_INSTANCE INDEX_TYPE_UINT32 PIPELINE_BIND_POINT_GRAPHICS
COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT FENCE_CREATE_SIGNALED_BIT SAMPLE_COUNT_1_BIT
QUERY_TYPE_TIMESTAMP QUERY_RESULT_64_BIT MEMORY_HEAP_DEVICE_LOCAL_BIT
SUBOPTIMAL_KHR ERROR_OUT_OF_DATE_KHR ERROR_DEVICE_LOST ERROR_SURFACE_LOST_KHR'''.split()
HANDLES = {}
for kind, n in re.findall(r'VK_DEFINE_(NON_DISPATCHABLE_)?HANDLE\(Vk(\w+)\)', H):
    HANDLES[n] = 'u64' if kind else 'Handle'
PLAIN = {'uint32_t': 'u32', 'int32_t': 'i32', 'uint64_t': 'u64', 'float': 'f32', 'size_t': 'usize', 'uint8_t': 'u8', 'char': 'c_char', 'void': 'c_void', 'Bool32': 'u32', 'DeviceSize': 'u64', 'DeviceAddress': 'u64', 'Result': 'i32', 'SampleMask': 'u32'}
unions = {'ClearValue', 'ClearColorValue'}
def ty(t, stars):
    t = t.replace('Vk', '', 1) if t.startswith('Vk') else t
    if t.startswith('PFN_'): base = 'Handle'
    elif t in PLAIN: base = PLAIN[t]
    elif t in HANDLES: base = HANDLES[t]
    elif t in STRUCTS or t in unions: base = t
    elif re.search(rf'typedef (?:enum Vk{t} |VkFlags\d* Vk{t};)', H): base = 'u32'
    else: base = 'c_void' if stars else sys.exit('what is ' + t)
    for s in stars: base = f'*{s} {base}'
    return base
def split(decl):
    """a declaration in C: its type for Rust, and its name"""
    m = re.match(r'\s*(const )?(?:struct )?(\w+)\s*((?:\*(?:\s*const)?\s*)*)(\w+)((?:\[\w+\])*)\s*$', decl)
    const, t, stars, name, dims = m.groups()
    n = stars.count('*')
    kinds = (['const' if const else 'mut'] + ['const' if const else 'mut'] * (n - 1)) if n else []
    r = ty(t, kinds)
    for d in reversed(re.findall(r'\[(\w+)\]', dims)):
        k = d if d.isdigit() else re.search(rf'#define {d}\s+(\d+)', H).group(1)
        r = f'[{r}; {k}]'
    return r, name
snake = lambda s: re.sub(r'(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])', '_', s).upper()
def value(n):
    v = re.search(rf'\bVK_{n} = (-?\w+)', H) or re.search(rf'\bVK_{n} = VK_(\w+)', H)
    v = v.group(1)
    return value(v.replace('VK_', '')) if v.startswith('VK_') else int(v, 0)
RUST = {'type': 'type_'}
out = ['//! The part of Vulkan the game uses, with the names it has there. Written by `tools/vulkan.py` from Khronos\' own header:',
       '//! what is missing is added to the lists in it.', '#![allow(non_snake_case, clippy::too_many_arguments)]', 'use std::ffi::{c_char, c_void};', 'pub type Handle = *mut c_void;', '']
out += ['#[repr(C)]', '#[derive(Clone, Copy)]', 'pub union ClearColorValue {', '    pub float32: [f32; 4],', '    pub uint32: [u32; 4],', '}', '#[repr(C)]', '#[derive(Clone, Copy)]', 'pub union ClearValue {', '    pub color: ClearColorValue,', '    pub depthStencil: ClearDepthStencilValue,', '}']
for s in STRUCTS:
    body = re.search(rf'typedef struct Vk{s} \{{(.*?)\}} Vk{s};', H, re.S).group(1)
    f = [split(d) for d in body.split(';') if d.strip()]
    out += ['#[repr(C)]', '#[derive(Clone, Copy)]', f'pub struct {s} {{'] + [f'    pub {RUST.get(n, n)}: {t},' for t, n in f] + ['}', f'impl Default for {s} {{', '    fn default() -> Self {']
    if f[0][1] == 'sType':
        k = {'PhysicalDeviceVulkan13Features': 'PHYSICAL_DEVICE_VULKAN_1_3_FEATURES', 'PhysicalDeviceFeatures2': 'PHYSICAL_DEVICE_FEATURES_2',
             'PhysicalDeviceMemoryProperties2': 'PHYSICAL_DEVICE_MEMORY_PROPERTIES_2'}.get(s, snake(s))
        out += [f'        Self {{ sType: {value("STRUCTURE_TYPE_" + k)}, ..unsafe {{ std::mem::zeroed() }} }}']
    else:
        out += ['        unsafe { std::mem::zeroed() }']
    out += ['    }', '}']
out.append('')
for c in CONST:
    v = value(c)
    out.append(f'pub const {c}: {"i32" if v < 0 or c == "SUBOPTIMAL_KHR" else "u32"} = {v};')
out.append('')
out += ['/// One table for every way there is to ask for a function.', 'macro_rules! table {', '    ($name:ident { $($f:ident: $n:literal fn($($p:ident: $a:ty),*) $(-> $r:ty)?;)* }) => {', '        pub struct $name { $(pub $f: unsafe extern "system" fn($($a),*) $(-> $r)?),* }', '        impl $name {', '            /// Asks for every function by its name. The driver answers with nothing for one it lacks.', '            pub fn load(ask: &dyn Fn(&std::ffi::CStr) -> *const c_void) -> Result<$name, String> {', '                Ok($name { $($f: {', '                    let p = ask($n);', '                    if p.is_null() { return Err(format!("Vulkan lacks {}", $n.to_string_lossy())) }', '                    // the driver gave this for exactly this name', '                    unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn($($a),*) $(-> $r)?>(p) }', '                }),* })', '            }', '        }', '    };', '}']
for name, l in [('Global', GLOBAL), ('Instance', INSTANCE), ('Device', DEVICE), ('Fault', FAULT), ('Trail', TRAIL)]:
    out.append(f'table!({name} {{')
    for f in l:
        r, args = re.search(rf'typedef (\w+) \(VKAPI_PTR \*PFN_vk{f}\)\((.*?)\);', H, re.S).groups()
        a = [split(x) for x in args.split(',')]
        ret = '' if r == 'void' else ' -> ' + ('i32' if r == 'VkResult' else '*const c_void' if r.startswith('PFN') else ty(r, []))
        out.append(f'    {f}: c"vk{f}" fn({", ".join(f"{RUST.get(n, n)}: {t}" for t, n in a)}){ret};')
    out.append('});')
open('engine/src/gl/vulkan/sys.rs', 'w').write('\n'.join(out) + '\n')
print(len(STRUCTS), 'structs,', len(GLOBAL + INSTANCE + DEVICE + FAULT + TRAIL), 'functions,', len(CONST), 'numbers')
