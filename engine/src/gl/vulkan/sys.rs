//! The part of Vulkan the game uses, with the names it has there. Written by `tools/vulkan.py` from Khronos' own header:
//! what is missing is added to the lists in it.
#![allow(non_snake_case, clippy::too_many_arguments)]
use std::ffi::{c_char, c_void};
pub type Handle = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub union ClearColorValue {
    pub float32: [f32; 4],
    pub uint32: [u32; 4],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union ClearValue {
    pub color: ClearColorValue,
    pub depthStencil: ClearDepthStencilValue,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplicationInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub pApplicationName: *const c_char,
    pub applicationVersion: u32,
    pub pEngineName: *const c_char,
    pub engineVersion: u32,
    pub apiVersion: u32,
}
impl Default for ApplicationInfo {
    fn default() -> Self {
        Self { sType: 0, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub pApplicationInfo: *const ApplicationInfo,
    pub enabledLayerCount: u32,
    pub ppEnabledLayerNames: *const *const c_char,
    pub enabledExtensionCount: u32,
    pub ppEnabledExtensionNames: *const *const c_char,
}
impl Default for InstanceCreateInfo {
    fn default() -> Self {
        Self { sType: 1, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeviceQueueCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub queueFamilyIndex: u32,
    pub queueCount: u32,
    pub pQueuePriorities: *const f32,
}
impl Default for DeviceQueueCreateInfo {
    fn default() -> Self {
        Self { sType: 2, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeviceCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub queueCreateInfoCount: u32,
    pub pQueueCreateInfos: *const DeviceQueueCreateInfo,
    pub enabledLayerCount: u32,
    pub ppEnabledLayerNames: *const *const c_char,
    pub enabledExtensionCount: u32,
    pub ppEnabledExtensionNames: *const *const c_char,
    pub pEnabledFeatures: *const PhysicalDeviceFeatures,
}
impl Default for DeviceCreateInfo {
    fn default() -> Self {
        Self { sType: 3, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceVulkan13Features {
    pub sType: u32,
    pub pNext: *mut c_void,
    pub robustImageAccess: u32,
    pub inlineUniformBlock: u32,
    pub descriptorBindingInlineUniformBlockUpdateAfterBind: u32,
    pub pipelineCreationCacheControl: u32,
    pub privateData: u32,
    pub shaderDemoteToHelperInvocation: u32,
    pub shaderTerminateInvocation: u32,
    pub subgroupSizeControl: u32,
    pub computeFullSubgroups: u32,
    pub synchronization2: u32,
    pub textureCompressionASTC_HDR: u32,
    pub shaderZeroInitializeWorkgroupMemory: u32,
    pub dynamicRendering: u32,
    pub shaderIntegerDotProduct: u32,
    pub maintenance4: u32,
}
impl Default for PhysicalDeviceVulkan13Features {
    fn default() -> Self {
        Self { sType: 53, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceFeatures2 {
    pub sType: u32,
    pub pNext: *mut c_void,
    pub features: PhysicalDeviceFeatures,
}
impl Default for PhysicalDeviceFeatures2 {
    fn default() -> Self {
        Self { sType: 1000059000, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceFeatures {
    pub robustBufferAccess: u32,
    pub fullDrawIndexUint32: u32,
    pub imageCubeArray: u32,
    pub independentBlend: u32,
    pub geometryShader: u32,
    pub tessellationShader: u32,
    pub sampleRateShading: u32,
    pub dualSrcBlend: u32,
    pub logicOp: u32,
    pub multiDrawIndirect: u32,
    pub drawIndirectFirstInstance: u32,
    pub depthClamp: u32,
    pub depthBiasClamp: u32,
    pub fillModeNonSolid: u32,
    pub depthBounds: u32,
    pub wideLines: u32,
    pub largePoints: u32,
    pub alphaToOne: u32,
    pub multiViewport: u32,
    pub samplerAnisotropy: u32,
    pub textureCompressionETC2: u32,
    pub textureCompressionASTC_LDR: u32,
    pub textureCompressionBC: u32,
    pub occlusionQueryPrecise: u32,
    pub pipelineStatisticsQuery: u32,
    pub vertexPipelineStoresAndAtomics: u32,
    pub fragmentStoresAndAtomics: u32,
    pub shaderTessellationAndGeometryPointSize: u32,
    pub shaderImageGatherExtended: u32,
    pub shaderStorageImageExtendedFormats: u32,
    pub shaderStorageImageMultisample: u32,
    pub shaderStorageImageReadWithoutFormat: u32,
    pub shaderStorageImageWriteWithoutFormat: u32,
    pub shaderUniformBufferArrayDynamicIndexing: u32,
    pub shaderSampledImageArrayDynamicIndexing: u32,
    pub shaderStorageBufferArrayDynamicIndexing: u32,
    pub shaderStorageImageArrayDynamicIndexing: u32,
    pub shaderClipDistance: u32,
    pub shaderCullDistance: u32,
    pub shaderFloat64: u32,
    pub shaderInt64: u32,
    pub shaderInt16: u32,
    pub shaderResourceResidency: u32,
    pub shaderResourceMinLod: u32,
    pub sparseBinding: u32,
    pub sparseResidencyBuffer: u32,
    pub sparseResidencyImage2D: u32,
    pub sparseResidencyImage3D: u32,
    pub sparseResidency2Samples: u32,
    pub sparseResidency4Samples: u32,
    pub sparseResidency8Samples: u32,
    pub sparseResidency16Samples: u32,
    pub sparseResidencyAliased: u32,
    pub variableMultisampleRate: u32,
    pub inheritedQueries: u32,
}
impl Default for PhysicalDeviceFeatures {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceLimits {
    pub maxImageDimension1D: u32,
    pub maxImageDimension2D: u32,
    pub maxImageDimension3D: u32,
    pub maxImageDimensionCube: u32,
    pub maxImageArrayLayers: u32,
    pub maxTexelBufferElements: u32,
    pub maxUniformBufferRange: u32,
    pub maxStorageBufferRange: u32,
    pub maxPushConstantsSize: u32,
    pub maxMemoryAllocationCount: u32,
    pub maxSamplerAllocationCount: u32,
    pub bufferImageGranularity: u64,
    pub sparseAddressSpaceSize: u64,
    pub maxBoundDescriptorSets: u32,
    pub maxPerStageDescriptorSamplers: u32,
    pub maxPerStageDescriptorUniformBuffers: u32,
    pub maxPerStageDescriptorStorageBuffers: u32,
    pub maxPerStageDescriptorSampledImages: u32,
    pub maxPerStageDescriptorStorageImages: u32,
    pub maxPerStageDescriptorInputAttachments: u32,
    pub maxPerStageResources: u32,
    pub maxDescriptorSetSamplers: u32,
    pub maxDescriptorSetUniformBuffers: u32,
    pub maxDescriptorSetUniformBuffersDynamic: u32,
    pub maxDescriptorSetStorageBuffers: u32,
    pub maxDescriptorSetStorageBuffersDynamic: u32,
    pub maxDescriptorSetSampledImages: u32,
    pub maxDescriptorSetStorageImages: u32,
    pub maxDescriptorSetInputAttachments: u32,
    pub maxVertexInputAttributes: u32,
    pub maxVertexInputBindings: u32,
    pub maxVertexInputAttributeOffset: u32,
    pub maxVertexInputBindingStride: u32,
    pub maxVertexOutputComponents: u32,
    pub maxTessellationGenerationLevel: u32,
    pub maxTessellationPatchSize: u32,
    pub maxTessellationControlPerVertexInputComponents: u32,
    pub maxTessellationControlPerVertexOutputComponents: u32,
    pub maxTessellationControlPerPatchOutputComponents: u32,
    pub maxTessellationControlTotalOutputComponents: u32,
    pub maxTessellationEvaluationInputComponents: u32,
    pub maxTessellationEvaluationOutputComponents: u32,
    pub maxGeometryShaderInvocations: u32,
    pub maxGeometryInputComponents: u32,
    pub maxGeometryOutputComponents: u32,
    pub maxGeometryOutputVertices: u32,
    pub maxGeometryTotalOutputComponents: u32,
    pub maxFragmentInputComponents: u32,
    pub maxFragmentOutputAttachments: u32,
    pub maxFragmentDualSrcAttachments: u32,
    pub maxFragmentCombinedOutputResources: u32,
    pub maxComputeSharedMemorySize: u32,
    pub maxComputeWorkGroupCount: [u32; 3],
    pub maxComputeWorkGroupInvocations: u32,
    pub maxComputeWorkGroupSize: [u32; 3],
    pub subPixelPrecisionBits: u32,
    pub subTexelPrecisionBits: u32,
    pub mipmapPrecisionBits: u32,
    pub maxDrawIndexedIndexValue: u32,
    pub maxDrawIndirectCount: u32,
    pub maxSamplerLodBias: f32,
    pub maxSamplerAnisotropy: f32,
    pub maxViewports: u32,
    pub maxViewportDimensions: [u32; 2],
    pub viewportBoundsRange: [f32; 2],
    pub viewportSubPixelBits: u32,
    pub minMemoryMapAlignment: usize,
    pub minTexelBufferOffsetAlignment: u64,
    pub minUniformBufferOffsetAlignment: u64,
    pub minStorageBufferOffsetAlignment: u64,
    pub minTexelOffset: i32,
    pub maxTexelOffset: u32,
    pub minTexelGatherOffset: i32,
    pub maxTexelGatherOffset: u32,
    pub minInterpolationOffset: f32,
    pub maxInterpolationOffset: f32,
    pub subPixelInterpolationOffsetBits: u32,
    pub maxFramebufferWidth: u32,
    pub maxFramebufferHeight: u32,
    pub maxFramebufferLayers: u32,
    pub framebufferColorSampleCounts: u32,
    pub framebufferDepthSampleCounts: u32,
    pub framebufferStencilSampleCounts: u32,
    pub framebufferNoAttachmentsSampleCounts: u32,
    pub maxColorAttachments: u32,
    pub sampledImageColorSampleCounts: u32,
    pub sampledImageIntegerSampleCounts: u32,
    pub sampledImageDepthSampleCounts: u32,
    pub sampledImageStencilSampleCounts: u32,
    pub storageImageSampleCounts: u32,
    pub maxSampleMaskWords: u32,
    pub timestampComputeAndGraphics: u32,
    pub timestampPeriod: f32,
    pub maxClipDistances: u32,
    pub maxCullDistances: u32,
    pub maxCombinedClipAndCullDistances: u32,
    pub discreteQueuePriorities: u32,
    pub pointSizeRange: [f32; 2],
    pub lineWidthRange: [f32; 2],
    pub pointSizeGranularity: f32,
    pub lineWidthGranularity: f32,
    pub strictLines: u32,
    pub standardSampleLocations: u32,
    pub optimalBufferCopyOffsetAlignment: u64,
    pub optimalBufferCopyRowPitchAlignment: u64,
    pub nonCoherentAtomSize: u64,
}
impl Default for PhysicalDeviceLimits {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceSparseProperties {
    pub residencyStandard2DBlockShape: u32,
    pub residencyStandard2DMultisampleBlockShape: u32,
    pub residencyStandard3DBlockShape: u32,
    pub residencyAlignedMipSize: u32,
    pub residencyNonResidentStrict: u32,
}
impl Default for PhysicalDeviceSparseProperties {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceProperties {
    pub apiVersion: u32,
    pub driverVersion: u32,
    pub vendorID: u32,
    pub deviceID: u32,
    pub deviceType: u32,
    pub deviceName: [c_char; 256],
    pub pipelineCacheUUID: [u8; 16],
    pub limits: PhysicalDeviceLimits,
    pub sparseProperties: PhysicalDeviceSparseProperties,
}
impl Default for PhysicalDeviceProperties {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueueFamilyProperties {
    pub queueFlags: u32,
    pub queueCount: u32,
    pub timestampValidBits: u32,
    pub minImageTransferGranularity: Extent3D,
}
impl Default for QueueFamilyProperties {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryType {
    pub propertyFlags: u32,
    pub heapIndex: u32,
}
impl Default for MemoryType {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryHeap {
    pub size: u64,
    pub flags: u32,
}
impl Default for MemoryHeap {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceMemoryProperties {
    pub memoryTypeCount: u32,
    pub memoryTypes: [MemoryType; 32],
    pub memoryHeapCount: u32,
    pub memoryHeaps: [MemoryHeap; 16],
}
impl Default for PhysicalDeviceMemoryProperties {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionProperties {
    pub extensionName: [c_char; 256],
    pub specVersion: u32,
}
impl Default for ExtensionProperties {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayerProperties {
    pub layerName: [c_char; 256],
    pub specVersion: u32,
    pub implementationVersion: u32,
    pub description: [c_char; 256],
}
impl Default for LayerProperties {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRequirements {
    pub size: u64,
    pub alignment: u64,
    pub memoryTypeBits: u32,
}
impl Default for MemoryRequirements {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub allocationSize: u64,
    pub memoryTypeIndex: u32,
}
impl Default for MemoryAllocateInfo {
    fn default() -> Self {
        Self { sType: 5, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub size: u64,
    pub usage: u32,
    pub sharingMode: u32,
    pub queueFamilyIndexCount: u32,
    pub pQueueFamilyIndices: *const u32,
}
impl Default for BufferCreateInfo {
    fn default() -> Self {
        Self { sType: 12, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub imageType: u32,
    pub format: u32,
    pub extent: Extent3D,
    pub mipLevels: u32,
    pub arrayLayers: u32,
    pub samples: u32,
    pub tiling: u32,
    pub usage: u32,
    pub sharingMode: u32,
    pub queueFamilyIndexCount: u32,
    pub pQueueFamilyIndices: *const u32,
    pub initialLayout: u32,
}
impl Default for ImageCreateInfo {
    fn default() -> Self {
        Self { sType: 14, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageViewCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub image: u64,
    pub viewType: u32,
    pub format: u32,
    pub components: ComponentMapping,
    pub subresourceRange: ImageSubresourceRange,
}
impl Default for ImageViewCreateInfo {
    fn default() -> Self {
        Self { sType: 15, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentMapping {
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub a: u32,
}
impl Default for ComponentMapping {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageSubresourceRange {
    pub aspectMask: u32,
    pub baseMipLevel: u32,
    pub levelCount: u32,
    pub baseArrayLayer: u32,
    pub layerCount: u32,
}
impl Default for ImageSubresourceRange {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageSubresourceLayers {
    pub aspectMask: u32,
    pub mipLevel: u32,
    pub baseArrayLayer: u32,
    pub layerCount: u32,
}
impl Default for ImageSubresourceLayers {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub magFilter: u32,
    pub minFilter: u32,
    pub mipmapMode: u32,
    pub addressModeU: u32,
    pub addressModeV: u32,
    pub addressModeW: u32,
    pub mipLodBias: f32,
    pub anisotropyEnable: u32,
    pub maxAnisotropy: f32,
    pub compareEnable: u32,
    pub compareOp: u32,
    pub minLod: f32,
    pub maxLod: f32,
    pub borderColor: u32,
    pub unnormalizedCoordinates: u32,
}
impl Default for SamplerCreateInfo {
    fn default() -> Self {
        Self { sType: 31, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extent2D {
    pub width: u32,
    pub height: u32,
}
impl Default for Extent2D {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extent3D {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
}
impl Default for Extent3D {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Offset2D {
    pub x: i32,
    pub y: i32,
}
impl Default for Offset2D {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Offset3D {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
impl Default for Offset3D {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rect2D {
    pub offset: Offset2D,
    pub extent: Extent2D,
}
impl Default for Rect2D {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Viewport {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub minDepth: f32,
    pub maxDepth: f32,
}
impl Default for Viewport {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SurfaceCapabilitiesKHR {
    pub minImageCount: u32,
    pub maxImageCount: u32,
    pub currentExtent: Extent2D,
    pub minImageExtent: Extent2D,
    pub maxImageExtent: Extent2D,
    pub maxImageArrayLayers: u32,
    pub supportedTransforms: u32,
    pub currentTransform: u32,
    pub supportedCompositeAlpha: u32,
    pub supportedUsageFlags: u32,
}
impl Default for SurfaceCapabilitiesKHR {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SurfaceFormatKHR {
    pub format: u32,
    pub colorSpace: u32,
}
impl Default for SurfaceFormatKHR {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwapchainCreateInfoKHR {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub surface: u64,
    pub minImageCount: u32,
    pub imageFormat: u32,
    pub imageColorSpace: u32,
    pub imageExtent: Extent2D,
    pub imageArrayLayers: u32,
    pub imageUsage: u32,
    pub imageSharingMode: u32,
    pub queueFamilyIndexCount: u32,
    pub pQueueFamilyIndices: *const u32,
    pub preTransform: u32,
    pub compositeAlpha: u32,
    pub presentMode: u32,
    pub clipped: u32,
    pub oldSwapchain: u64,
}
impl Default for SwapchainCreateInfoKHR {
    fn default() -> Self {
        Self { sType: 1000001000, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PresentInfoKHR {
    pub sType: u32,
    pub pNext: *const c_void,
    pub waitSemaphoreCount: u32,
    pub pWaitSemaphores: *const u64,
    pub swapchainCount: u32,
    pub pSwapchains: *const u64,
    pub pImageIndices: *const u32,
    pub pResults: *mut i32,
}
impl Default for PresentInfoKHR {
    fn default() -> Self {
        Self { sType: 1000001001, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubmitInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub waitSemaphoreCount: u32,
    pub pWaitSemaphores: *const u64,
    pub pWaitDstStageMask: *const u32,
    pub commandBufferCount: u32,
    pub pCommandBuffers: *const Handle,
    pub signalSemaphoreCount: u32,
    pub pSignalSemaphores: *const u64,
}
impl Default for SubmitInfo {
    fn default() -> Self {
        Self { sType: 4, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FenceCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
}
impl Default for FenceCreateInfo {
    fn default() -> Self {
        Self { sType: 8, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
}
impl Default for SemaphoreCreateInfo {
    fn default() -> Self {
        Self { sType: 9, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandPoolCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub queueFamilyIndex: u32,
}
impl Default for CommandPoolCreateInfo {
    fn default() -> Self {
        Self { sType: 39, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandBufferAllocateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub commandPool: u64,
    pub level: u32,
    pub commandBufferCount: u32,
}
impl Default for CommandBufferAllocateInfo {
    fn default() -> Self {
        Self { sType: 40, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandBufferBeginInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub pInheritanceInfo: *const c_void,
}
impl Default for CommandBufferBeginInfo {
    fn default() -> Self {
        Self { sType: 42, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageMemoryBarrier {
    pub sType: u32,
    pub pNext: *const c_void,
    pub srcAccessMask: u32,
    pub dstAccessMask: u32,
    pub oldLayout: u32,
    pub newLayout: u32,
    pub srcQueueFamilyIndex: u32,
    pub dstQueueFamilyIndex: u32,
    pub image: u64,
    pub subresourceRange: ImageSubresourceRange,
}
impl Default for ImageMemoryBarrier {
    fn default() -> Self {
        Self { sType: 45, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferMemoryBarrier {
    pub sType: u32,
    pub pNext: *const c_void,
    pub srcAccessMask: u32,
    pub dstAccessMask: u32,
    pub srcQueueFamilyIndex: u32,
    pub dstQueueFamilyIndex: u32,
    pub buffer: u64,
    pub offset: u64,
    pub size: u64,
}
impl Default for BufferMemoryBarrier {
    fn default() -> Self {
        Self { sType: 44, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryBarrier {
    pub sType: u32,
    pub pNext: *const c_void,
    pub srcAccessMask: u32,
    pub dstAccessMask: u32,
}
impl Default for MemoryBarrier {
    fn default() -> Self {
        Self { sType: 46, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferCopy {
    pub srcOffset: u64,
    pub dstOffset: u64,
    pub size: u64,
}
impl Default for BufferCopy {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferImageCopy {
    pub bufferOffset: u64,
    pub bufferRowLength: u32,
    pub bufferImageHeight: u32,
    pub imageSubresource: ImageSubresourceLayers,
    pub imageOffset: Offset3D,
    pub imageExtent: Extent3D,
}
impl Default for BufferImageCopy {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageBlit {
    pub srcSubresource: ImageSubresourceLayers,
    pub srcOffsets: [Offset3D; 2],
    pub dstSubresource: ImageSubresourceLayers,
    pub dstOffsets: [Offset3D; 2],
}
impl Default for ImageBlit {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShaderModuleCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub codeSize: usize,
    pub pCode: *const u32,
}
impl Default for ShaderModuleCreateInfo {
    fn default() -> Self {
        Self { sType: 16, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationMapEntry {
    pub constantID: u32,
    pub offset: u32,
    pub size: usize,
}
impl Default for SpecializationMapEntry {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationInfo {
    pub mapEntryCount: u32,
    pub pMapEntries: *const SpecializationMapEntry,
    pub dataSize: usize,
    pub pData: *const c_void,
}
impl Default for SpecializationInfo {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineShaderStageCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub stage: u32,
    pub module: u64,
    pub pName: *const c_char,
    pub pSpecializationInfo: *const SpecializationInfo,
}
impl Default for PipelineShaderStageCreateInfo {
    fn default() -> Self {
        Self { sType: 18, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VertexInputBindingDescription {
    pub binding: u32,
    pub stride: u32,
    pub inputRate: u32,
}
impl Default for VertexInputBindingDescription {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VertexInputAttributeDescription {
    pub location: u32,
    pub binding: u32,
    pub format: u32,
    pub offset: u32,
}
impl Default for VertexInputAttributeDescription {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineVertexInputStateCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub vertexBindingDescriptionCount: u32,
    pub pVertexBindingDescriptions: *const VertexInputBindingDescription,
    pub vertexAttributeDescriptionCount: u32,
    pub pVertexAttributeDescriptions: *const VertexInputAttributeDescription,
}
impl Default for PipelineVertexInputStateCreateInfo {
    fn default() -> Self {
        Self { sType: 19, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineInputAssemblyStateCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub topology: u32,
    pub primitiveRestartEnable: u32,
}
impl Default for PipelineInputAssemblyStateCreateInfo {
    fn default() -> Self {
        Self { sType: 20, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineTessellationStateCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub patchControlPoints: u32,
}
impl Default for PipelineTessellationStateCreateInfo {
    fn default() -> Self {
        Self { sType: 21, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineViewportStateCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub viewportCount: u32,
    pub pViewports: *const Viewport,
    pub scissorCount: u32,
    pub pScissors: *const Rect2D,
}
impl Default for PipelineViewportStateCreateInfo {
    fn default() -> Self {
        Self { sType: 22, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineRasterizationStateCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub depthClampEnable: u32,
    pub rasterizerDiscardEnable: u32,
    pub polygonMode: u32,
    pub cullMode: u32,
    pub frontFace: u32,
    pub depthBiasEnable: u32,
    pub depthBiasConstantFactor: f32,
    pub depthBiasClamp: f32,
    pub depthBiasSlopeFactor: f32,
    pub lineWidth: f32,
}
impl Default for PipelineRasterizationStateCreateInfo {
    fn default() -> Self {
        Self { sType: 23, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineMultisampleStateCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub rasterizationSamples: u32,
    pub sampleShadingEnable: u32,
    pub minSampleShading: f32,
    pub pSampleMask: *const u32,
    pub alphaToCoverageEnable: u32,
    pub alphaToOneEnable: u32,
}
impl Default for PipelineMultisampleStateCreateInfo {
    fn default() -> Self {
        Self { sType: 24, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StencilOpState {
    pub failOp: u32,
    pub passOp: u32,
    pub depthFailOp: u32,
    pub compareOp: u32,
    pub compareMask: u32,
    pub writeMask: u32,
    pub reference: u32,
}
impl Default for StencilOpState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineDepthStencilStateCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub depthTestEnable: u32,
    pub depthWriteEnable: u32,
    pub depthCompareOp: u32,
    pub depthBoundsTestEnable: u32,
    pub stencilTestEnable: u32,
    pub front: StencilOpState,
    pub back: StencilOpState,
    pub minDepthBounds: f32,
    pub maxDepthBounds: f32,
}
impl Default for PipelineDepthStencilStateCreateInfo {
    fn default() -> Self {
        Self { sType: 25, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineColorBlendAttachmentState {
    pub blendEnable: u32,
    pub srcColorBlendFactor: u32,
    pub dstColorBlendFactor: u32,
    pub colorBlendOp: u32,
    pub srcAlphaBlendFactor: u32,
    pub dstAlphaBlendFactor: u32,
    pub alphaBlendOp: u32,
    pub colorWriteMask: u32,
}
impl Default for PipelineColorBlendAttachmentState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineColorBlendStateCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub logicOpEnable: u32,
    pub logicOp: u32,
    pub attachmentCount: u32,
    pub pAttachments: *const PipelineColorBlendAttachmentState,
    pub blendConstants: [f32; 4],
}
impl Default for PipelineColorBlendStateCreateInfo {
    fn default() -> Self {
        Self { sType: 26, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineDynamicStateCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub dynamicStateCount: u32,
    pub pDynamicStates: *const u32,
}
impl Default for PipelineDynamicStateCreateInfo {
    fn default() -> Self {
        Self { sType: 27, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphicsPipelineCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub stageCount: u32,
    pub pStages: *const PipelineShaderStageCreateInfo,
    pub pVertexInputState: *const PipelineVertexInputStateCreateInfo,
    pub pInputAssemblyState: *const PipelineInputAssemblyStateCreateInfo,
    pub pTessellationState: *const PipelineTessellationStateCreateInfo,
    pub pViewportState: *const PipelineViewportStateCreateInfo,
    pub pRasterizationState: *const PipelineRasterizationStateCreateInfo,
    pub pMultisampleState: *const PipelineMultisampleStateCreateInfo,
    pub pDepthStencilState: *const PipelineDepthStencilStateCreateInfo,
    pub pColorBlendState: *const PipelineColorBlendStateCreateInfo,
    pub pDynamicState: *const PipelineDynamicStateCreateInfo,
    pub layout: u64,
    pub renderPass: u64,
    pub subpass: u32,
    pub basePipelineHandle: u64,
    pub basePipelineIndex: i32,
}
impl Default for GraphicsPipelineCreateInfo {
    fn default() -> Self {
        Self { sType: 28, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineRenderingCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub viewMask: u32,
    pub colorAttachmentCount: u32,
    pub pColorAttachmentFormats: *const u32,
    pub depthAttachmentFormat: u32,
    pub stencilAttachmentFormat: u32,
}
impl Default for PipelineRenderingCreateInfo {
    fn default() -> Self {
        Self { sType: 1000044002, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineCacheCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub initialDataSize: usize,
    pub pInitialData: *const c_void,
}
impl Default for PipelineCacheCreateInfo {
    fn default() -> Self {
        Self { sType: 17, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RenderingAttachmentInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub imageView: u64,
    pub imageLayout: u32,
    pub resolveMode: u32,
    pub resolveImageView: u64,
    pub resolveImageLayout: u32,
    pub loadOp: u32,
    pub storeOp: u32,
    pub clearValue: ClearValue,
}
impl Default for RenderingAttachmentInfo {
    fn default() -> Self {
        Self { sType: 1000044001, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RenderingInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub renderArea: Rect2D,
    pub layerCount: u32,
    pub viewMask: u32,
    pub colorAttachmentCount: u32,
    pub pColorAttachments: *const RenderingAttachmentInfo,
    pub pDepthAttachment: *const RenderingAttachmentInfo,
    pub pStencilAttachment: *const RenderingAttachmentInfo,
}
impl Default for RenderingInfo {
    fn default() -> Self {
        Self { sType: 1000044000, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorSetLayoutBinding {
    pub binding: u32,
    pub descriptorType: u32,
    pub descriptorCount: u32,
    pub stageFlags: u32,
    pub pImmutableSamplers: *const u64,
}
impl Default for DescriptorSetLayoutBinding {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorSetLayoutCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub bindingCount: u32,
    pub pBindings: *const DescriptorSetLayoutBinding,
}
impl Default for DescriptorSetLayoutCreateInfo {
    fn default() -> Self {
        Self { sType: 32, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushConstantRange {
    pub stageFlags: u32,
    pub offset: u32,
    pub size: u32,
}
impl Default for PushConstantRange {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineLayoutCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub setLayoutCount: u32,
    pub pSetLayouts: *const u64,
    pub pushConstantRangeCount: u32,
    pub pPushConstantRanges: *const PushConstantRange,
}
impl Default for PipelineLayoutCreateInfo {
    fn default() -> Self {
        Self { sType: 30, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorPoolSize {
    pub type_: u32,
    pub descriptorCount: u32,
}
impl Default for DescriptorPoolSize {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorPoolCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub maxSets: u32,
    pub poolSizeCount: u32,
    pub pPoolSizes: *const DescriptorPoolSize,
}
impl Default for DescriptorPoolCreateInfo {
    fn default() -> Self {
        Self { sType: 33, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorSetAllocateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub descriptorPool: u64,
    pub descriptorSetCount: u32,
    pub pSetLayouts: *const u64,
}
impl Default for DescriptorSetAllocateInfo {
    fn default() -> Self {
        Self { sType: 34, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorImageInfo {
    pub sampler: u64,
    pub imageView: u64,
    pub imageLayout: u32,
}
impl Default for DescriptorImageInfo {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorBufferInfo {
    pub buffer: u64,
    pub offset: u64,
    pub range: u64,
}
impl Default for DescriptorBufferInfo {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteDescriptorSet {
    pub sType: u32,
    pub pNext: *const c_void,
    pub dstSet: u64,
    pub dstBinding: u32,
    pub dstArrayElement: u32,
    pub descriptorCount: u32,
    pub descriptorType: u32,
    pub pImageInfo: *const DescriptorImageInfo,
    pub pBufferInfo: *const DescriptorBufferInfo,
    pub pTexelBufferView: *const u64,
}
impl Default for WriteDescriptorSet {
    fn default() -> Self {
        Self { sType: 35, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearDepthStencilValue {
    pub depth: f32,
    pub stencil: u32,
}
impl Default for ClearDepthStencilValue {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearAttachment {
    pub aspectMask: u32,
    pub colorAttachment: u32,
    pub clearValue: ClearValue,
}
impl Default for ClearAttachment {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearRect {
    pub rect: Rect2D,
    pub baseArrayLayer: u32,
    pub layerCount: u32,
}
impl Default for ClearRect {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugUtilsMessengerCreateInfoEXT {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub messageSeverity: u32,
    pub messageType: u32,
    pub pfnUserCallback: Handle,
    pub pUserData: *mut c_void,
}
impl Default for DebugUtilsMessengerCreateInfoEXT {
    fn default() -> Self {
        Self { sType: 1000128004, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryPoolCreateInfo {
    pub sType: u32,
    pub pNext: *const c_void,
    pub flags: u32,
    pub queryType: u32,
    pub queryCount: u32,
    pub pipelineStatistics: u32,
}
impl Default for QueryPoolCreateInfo {
    fn default() -> Self {
        Self { sType: 11, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceMemoryProperties2 {
    pub sType: u32,
    pub pNext: *mut c_void,
    pub memoryProperties: PhysicalDeviceMemoryProperties,
}
impl Default for PhysicalDeviceMemoryProperties2 {
    fn default() -> Self {
        Self { sType: 1000059006, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceMemoryBudgetPropertiesEXT {
    pub sType: u32,
    pub pNext: *mut c_void,
    pub heapBudget: [u64; 16],
    pub heapUsage: [u64; 16],
}
impl Default for PhysicalDeviceMemoryBudgetPropertiesEXT {
    fn default() -> Self {
        Self { sType: 1000237000, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceFaultFeaturesEXT {
    pub sType: u32,
    pub pNext: *mut c_void,
    pub deviceFault: u32,
    pub deviceFaultVendorBinary: u32,
}
impl Default for PhysicalDeviceFaultFeaturesEXT {
    fn default() -> Self {
        Self { sType: 1000341000, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeviceFaultCountsEXT {
    pub sType: u32,
    pub pNext: *mut c_void,
    pub addressInfoCount: u32,
    pub vendorInfoCount: u32,
    pub vendorBinarySize: u64,
}
impl Default for DeviceFaultCountsEXT {
    fn default() -> Self {
        Self { sType: 1000341001, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeviceFaultInfoEXT {
    pub sType: u32,
    pub pNext: *mut c_void,
    pub description: [c_char; 256],
    pub pAddressInfos: *mut DeviceFaultAddressInfoEXT,
    pub pVendorInfos: *mut DeviceFaultVendorInfoEXT,
    pub pVendorBinaryData: *mut c_void,
}
impl Default for DeviceFaultInfoEXT {
    fn default() -> Self {
        Self { sType: 1000341002, ..unsafe { std::mem::zeroed() } }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeviceFaultAddressInfoEXT {
    pub addressType: u32,
    pub reportedAddress: u64,
    pub addressPrecision: u64,
}
impl Default for DeviceFaultAddressInfoEXT {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeviceFaultVendorInfoEXT {
    pub description: [c_char; 256],
    pub vendorFaultCode: u64,
    pub vendorFaultData: u64,
}
impl Default for DeviceFaultVendorInfoEXT {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointDataNV {
    pub sType: u32,
    pub pNext: *mut c_void,
    pub stage: u32,
    pub pCheckpointMarker: *mut c_void,
}
impl Default for CheckpointDataNV {
    fn default() -> Self {
        Self { sType: 1000206000, ..unsafe { std::mem::zeroed() } }
    }
}

pub const FORMAT_UNDEFINED: u32 = 0;
pub const FORMAT_R8_UNORM: u32 = 9;
pub const FORMAT_R8G8B8A8_UNORM: u32 = 37;
pub const FORMAT_R8G8B8A8_SNORM: u32 = 38;
pub const FORMAT_R8G8B8A8_UINT: u32 = 41;
pub const FORMAT_B8G8R8A8_UNORM: u32 = 44;
pub const FORMAT_R16G16_SNORM: u32 = 78;
pub const FORMAT_R16G16B16A16_SFLOAT: u32 = 97;
pub const FORMAT_R32_SFLOAT: u32 = 100;
pub const FORMAT_R32G32_SFLOAT: u32 = 103;
pub const FORMAT_R32G32B32_SFLOAT: u32 = 106;
pub const FORMAT_R32G32B32A32_SFLOAT: u32 = 109;
pub const FORMAT_D32_SFLOAT: u32 = 126;
pub const IMAGE_LAYOUT_UNDEFINED: u32 = 0;
pub const IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL: u32 = 2;
pub const IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL: u32 = 3;
pub const IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL: u32 = 5;
pub const IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL: u32 = 6;
pub const IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL: u32 = 7;
pub const IMAGE_LAYOUT_PRESENT_SRC_KHR: u32 = 1000001002;
pub const IMAGE_USAGE_TRANSFER_SRC_BIT: u32 = 1;
pub const IMAGE_USAGE_TRANSFER_DST_BIT: u32 = 2;
pub const IMAGE_USAGE_SAMPLED_BIT: u32 = 4;
pub const IMAGE_USAGE_COLOR_ATTACHMENT_BIT: u32 = 16;
pub const IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT: u32 = 32;
pub const IMAGE_ASPECT_COLOR_BIT: u32 = 1;
pub const IMAGE_ASPECT_DEPTH_BIT: u32 = 2;
pub const IMAGE_TYPE_2D: u32 = 1;
pub const IMAGE_VIEW_TYPE_2D: u32 = 1;
pub const BUFFER_USAGE_TRANSFER_SRC_BIT: u32 = 1;
pub const BUFFER_USAGE_TRANSFER_DST_BIT: u32 = 2;
pub const BUFFER_USAGE_UNIFORM_BUFFER_BIT: u32 = 16;
pub const BUFFER_USAGE_INDEX_BUFFER_BIT: u32 = 64;
pub const BUFFER_USAGE_VERTEX_BUFFER_BIT: u32 = 128;
pub const MEMORY_PROPERTY_DEVICE_LOCAL_BIT: u32 = 1;
pub const MEMORY_PROPERTY_HOST_VISIBLE_BIT: u32 = 2;
pub const MEMORY_PROPERTY_HOST_COHERENT_BIT: u32 = 4;
pub const MEMORY_PROPERTY_HOST_CACHED_BIT: u32 = 8;
pub const QUEUE_GRAPHICS_BIT: u32 = 1;
pub const PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU: u32 = 1;
pub const PHYSICAL_DEVICE_TYPE_DISCRETE_GPU: u32 = 2;
pub const PHYSICAL_DEVICE_TYPE_CPU: u32 = 4;
pub const PRESENT_MODE_IMMEDIATE_KHR: u32 = 0;
pub const PRESENT_MODE_MAILBOX_KHR: u32 = 1;
pub const PRESENT_MODE_FIFO_KHR: u32 = 2;
pub const COLOR_SPACE_SRGB_NONLINEAR_KHR: u32 = 0;
pub const COMPOSITE_ALPHA_OPAQUE_BIT_KHR: u32 = 1;
pub const PIPELINE_STAGE_TOP_OF_PIPE_BIT: u32 = 1;
pub const PIPELINE_STAGE_VERTEX_INPUT_BIT: u32 = 4;
pub const PIPELINE_STAGE_VERTEX_SHADER_BIT: u32 = 8;
pub const PIPELINE_STAGE_FRAGMENT_SHADER_BIT: u32 = 128;
pub const PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT: u32 = 256;
pub const PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT: u32 = 512;
pub const PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT: u32 = 1024;
pub const PIPELINE_STAGE_TRANSFER_BIT: u32 = 4096;
pub const PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT: u32 = 8192;
pub const PIPELINE_STAGE_HOST_BIT: u32 = 16384;
pub const PIPELINE_STAGE_ALL_COMMANDS_BIT: u32 = 65536;
pub const ACCESS_INDEX_READ_BIT: u32 = 2;
pub const ACCESS_VERTEX_ATTRIBUTE_READ_BIT: u32 = 4;
pub const ACCESS_SHADER_READ_BIT: u32 = 32;
pub const ACCESS_COLOR_ATTACHMENT_READ_BIT: u32 = 128;
pub const ACCESS_COLOR_ATTACHMENT_WRITE_BIT: u32 = 256;
pub const ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT: u32 = 512;
pub const ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT: u32 = 1024;
pub const ACCESS_TRANSFER_READ_BIT: u32 = 2048;
pub const ACCESS_TRANSFER_WRITE_BIT: u32 = 4096;
pub const ACCESS_HOST_READ_BIT: u32 = 8192;
pub const DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER: u32 = 1;
pub const DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC: u32 = 8;
pub const SHADER_STAGE_VERTEX_BIT: u32 = 1;
pub const SHADER_STAGE_FRAGMENT_BIT: u32 = 16;
pub const FILTER_NEAREST: u32 = 0;
pub const FILTER_LINEAR: u32 = 1;
pub const SAMPLER_MIPMAP_MODE_NEAREST: u32 = 0;
pub const SAMPLER_MIPMAP_MODE_LINEAR: u32 = 1;
pub const SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE: u32 = 2;
pub const COMPARE_OP_LESS_OR_EQUAL: u32 = 3;
pub const COMPARE_OP_ALWAYS: u32 = 7;
pub const CULL_MODE_NONE: u32 = 0;
pub const CULL_MODE_BACK_BIT: u32 = 2;
pub const FRONT_FACE_COUNTER_CLOCKWISE: u32 = 0;
pub const FRONT_FACE_CLOCKWISE: u32 = 1;
pub const BLEND_FACTOR_ZERO: u32 = 0;
pub const BLEND_FACTOR_ONE: u32 = 1;
pub const BLEND_FACTOR_SRC_ALPHA: u32 = 6;
pub const BLEND_FACTOR_ONE_MINUS_SRC_ALPHA: u32 = 7;
pub const DYNAMIC_STATE_VIEWPORT: u32 = 0;
pub const DYNAMIC_STATE_SCISSOR: u32 = 1;
pub const DYNAMIC_STATE_DEPTH_BIAS: u32 = 3;
pub const DYNAMIC_STATE_CULL_MODE: u32 = 1000267000;
pub const DYNAMIC_STATE_FRONT_FACE: u32 = 1000267001;
pub const DYNAMIC_STATE_DEPTH_TEST_ENABLE: u32 = 1000267006;
pub const DYNAMIC_STATE_DEPTH_WRITE_ENABLE: u32 = 1000267007;
pub const DYNAMIC_STATE_DEPTH_COMPARE_OP: u32 = 1000267008;
pub const DYNAMIC_STATE_DEPTH_BIAS_ENABLE: u32 = 1000377002;
pub const ATTACHMENT_LOAD_OP_LOAD: u32 = 0;
pub const ATTACHMENT_LOAD_OP_CLEAR: u32 = 1;
pub const ATTACHMENT_LOAD_OP_DONT_CARE: u32 = 2;
pub const ATTACHMENT_STORE_OP_STORE: u32 = 0;
pub const PRIMITIVE_TOPOLOGY_TRIANGLE_LIST: u32 = 3;
pub const VERTEX_INPUT_RATE_VERTEX: u32 = 0;
pub const VERTEX_INPUT_RATE_INSTANCE: u32 = 1;
pub const INDEX_TYPE_UINT32: u32 = 1;
pub const PIPELINE_BIND_POINT_GRAPHICS: u32 = 0;
pub const COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT: u32 = 1;
pub const FENCE_CREATE_SIGNALED_BIT: u32 = 1;
pub const SAMPLE_COUNT_1_BIT: u32 = 1;
pub const QUERY_TYPE_TIMESTAMP: u32 = 2;
pub const QUERY_RESULT_64_BIT: u32 = 1;
pub const MEMORY_HEAP_DEVICE_LOCAL_BIT: u32 = 1;
pub const SUBOPTIMAL_KHR: i32 = 1000001003;
pub const ERROR_OUT_OF_DATE_KHR: i32 = -1000001004;
pub const ERROR_DEVICE_LOST: i32 = -4;
pub const ERROR_SURFACE_LOST_KHR: i32 = -1000000000;

/// One table for every way there is to ask for a function.
macro_rules! table {
    ($name:ident { $($f:ident: $n:literal fn($($p:ident: $a:ty),*) $(-> $r:ty)?;)* }) => {
        pub struct $name { $(pub $f: unsafe extern "system" fn($($a),*) $(-> $r)?),* }
        impl $name {
            /// Asks for every function by its name. The driver answers with nothing for one it lacks.
            pub fn load(ask: &dyn Fn(&std::ffi::CStr) -> *const c_void) -> Result<$name, String> {
                Ok($name { $($f: {
                    let p = ask($n);
                    if p.is_null() { return Err(format!("Vulkan lacks {}", $n.to_string_lossy())) }
                    // the driver gave this for exactly this name
                    unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn($($a),*) $(-> $r)?>(p) }
                }),* })
            }
        }
    };
}
table!(Global {
    CreateInstance: c"vkCreateInstance" fn(pCreateInfo: *const InstanceCreateInfo, pAllocator: *const c_void, pInstance: *mut Handle) -> i32;
    EnumerateInstanceLayerProperties: c"vkEnumerateInstanceLayerProperties" fn(pPropertyCount: *mut u32, pProperties: *mut LayerProperties) -> i32;
    EnumerateInstanceVersion: c"vkEnumerateInstanceVersion" fn(pApiVersion: *mut u32) -> i32;
});
table!(Instance {
    DestroyInstance: c"vkDestroyInstance" fn(instance: Handle, pAllocator: *const c_void);
    EnumeratePhysicalDevices: c"vkEnumeratePhysicalDevices" fn(instance: Handle, pPhysicalDeviceCount: *mut u32, pPhysicalDevices: *mut Handle) -> i32;
    GetPhysicalDeviceProperties: c"vkGetPhysicalDeviceProperties" fn(physicalDevice: Handle, pProperties: *mut PhysicalDeviceProperties);
    GetPhysicalDeviceQueueFamilyProperties: c"vkGetPhysicalDeviceQueueFamilyProperties" fn(physicalDevice: Handle, pQueueFamilyPropertyCount: *mut u32, pQueueFamilyProperties: *mut QueueFamilyProperties);
    GetPhysicalDeviceMemoryProperties: c"vkGetPhysicalDeviceMemoryProperties" fn(physicalDevice: Handle, pMemoryProperties: *mut PhysicalDeviceMemoryProperties);
    GetPhysicalDeviceFeatures2: c"vkGetPhysicalDeviceFeatures2" fn(physicalDevice: Handle, pFeatures: *mut PhysicalDeviceFeatures2);
    EnumerateDeviceExtensionProperties: c"vkEnumerateDeviceExtensionProperties" fn(physicalDevice: Handle, pLayerName: *const c_char, pPropertyCount: *mut u32, pProperties: *mut ExtensionProperties) -> i32;
    CreateDevice: c"vkCreateDevice" fn(physicalDevice: Handle, pCreateInfo: *const DeviceCreateInfo, pAllocator: *const c_void, pDevice: *mut Handle) -> i32;
    GetDeviceProcAddr: c"vkGetDeviceProcAddr" fn(device: Handle, pName: *const c_char) -> *const c_void;
    GetPhysicalDeviceSurfaceSupportKHR: c"vkGetPhysicalDeviceSurfaceSupportKHR" fn(physicalDevice: Handle, queueFamilyIndex: u32, surface: u64, pSupported: *mut u32) -> i32;
    GetPhysicalDeviceSurfaceCapabilitiesKHR: c"vkGetPhysicalDeviceSurfaceCapabilitiesKHR" fn(physicalDevice: Handle, surface: u64, pSurfaceCapabilities: *mut SurfaceCapabilitiesKHR) -> i32;
    GetPhysicalDeviceSurfaceFormatsKHR: c"vkGetPhysicalDeviceSurfaceFormatsKHR" fn(physicalDevice: Handle, surface: u64, pSurfaceFormatCount: *mut u32, pSurfaceFormats: *mut SurfaceFormatKHR) -> i32;
    GetPhysicalDeviceSurfacePresentModesKHR: c"vkGetPhysicalDeviceSurfacePresentModesKHR" fn(physicalDevice: Handle, surface: u64, pPresentModeCount: *mut u32, pPresentModes: *mut u32) -> i32;
    DestroySurfaceKHR: c"vkDestroySurfaceKHR" fn(instance: Handle, surface: u64, pAllocator: *const c_void);
    GetPhysicalDeviceMemoryProperties2: c"vkGetPhysicalDeviceMemoryProperties2" fn(physicalDevice: Handle, pMemoryProperties: *mut PhysicalDeviceMemoryProperties2);
});
table!(Device {
    DestroyDevice: c"vkDestroyDevice" fn(device: Handle, pAllocator: *const c_void);
    GetDeviceQueue: c"vkGetDeviceQueue" fn(device: Handle, queueFamilyIndex: u32, queueIndex: u32, pQueue: *mut Handle);
    DeviceWaitIdle: c"vkDeviceWaitIdle" fn(device: Handle) -> i32;
    QueueSubmit: c"vkQueueSubmit" fn(queue: Handle, submitCount: u32, pSubmits: *const SubmitInfo, fence: u64) -> i32;
    CreateFence: c"vkCreateFence" fn(device: Handle, pCreateInfo: *const FenceCreateInfo, pAllocator: *const c_void, pFence: *mut u64) -> i32;
    WaitForFences: c"vkWaitForFences" fn(device: Handle, fenceCount: u32, pFences: *const u64, waitAll: u32, timeout: u64) -> i32;
    ResetFences: c"vkResetFences" fn(device: Handle, fenceCount: u32, pFences: *const u64) -> i32;
    CreateSemaphore: c"vkCreateSemaphore" fn(device: Handle, pCreateInfo: *const SemaphoreCreateInfo, pAllocator: *const c_void, pSemaphore: *mut u64) -> i32;
    DestroySemaphore: c"vkDestroySemaphore" fn(device: Handle, semaphore: u64, pAllocator: *const c_void);
    CreateCommandPool: c"vkCreateCommandPool" fn(device: Handle, pCreateInfo: *const CommandPoolCreateInfo, pAllocator: *const c_void, pCommandPool: *mut u64) -> i32;
    ResetCommandPool: c"vkResetCommandPool" fn(device: Handle, commandPool: u64, flags: u32) -> i32;
    AllocateCommandBuffers: c"vkAllocateCommandBuffers" fn(device: Handle, pAllocateInfo: *const CommandBufferAllocateInfo, pCommandBuffers: *mut Handle) -> i32;
    BeginCommandBuffer: c"vkBeginCommandBuffer" fn(commandBuffer: Handle, pBeginInfo: *const CommandBufferBeginInfo) -> i32;
    EndCommandBuffer: c"vkEndCommandBuffer" fn(commandBuffer: Handle) -> i32;
    AllocateMemory: c"vkAllocateMemory" fn(device: Handle, pAllocateInfo: *const MemoryAllocateInfo, pAllocator: *const c_void, pMemory: *mut u64) -> i32;
    FreeMemory: c"vkFreeMemory" fn(device: Handle, memory: u64, pAllocator: *const c_void);
    MapMemory: c"vkMapMemory" fn(device: Handle, memory: u64, offset: u64, size: u64, flags: u32, ppData: *mut *mut c_void) -> i32;
    CreateBuffer: c"vkCreateBuffer" fn(device: Handle, pCreateInfo: *const BufferCreateInfo, pAllocator: *const c_void, pBuffer: *mut u64) -> i32;
    DestroyBuffer: c"vkDestroyBuffer" fn(device: Handle, buffer: u64, pAllocator: *const c_void);
    GetBufferMemoryRequirements: c"vkGetBufferMemoryRequirements" fn(device: Handle, buffer: u64, pMemoryRequirements: *mut MemoryRequirements);
    BindBufferMemory: c"vkBindBufferMemory" fn(device: Handle, buffer: u64, memory: u64, memoryOffset: u64) -> i32;
    CreateImage: c"vkCreateImage" fn(device: Handle, pCreateInfo: *const ImageCreateInfo, pAllocator: *const c_void, pImage: *mut u64) -> i32;
    DestroyImage: c"vkDestroyImage" fn(device: Handle, image: u64, pAllocator: *const c_void);
    GetImageMemoryRequirements: c"vkGetImageMemoryRequirements" fn(device: Handle, image: u64, pMemoryRequirements: *mut MemoryRequirements);
    BindImageMemory: c"vkBindImageMemory" fn(device: Handle, image: u64, memory: u64, memoryOffset: u64) -> i32;
    CreateImageView: c"vkCreateImageView" fn(device: Handle, pCreateInfo: *const ImageViewCreateInfo, pAllocator: *const c_void, pView: *mut u64) -> i32;
    DestroyImageView: c"vkDestroyImageView" fn(device: Handle, imageView: u64, pAllocator: *const c_void);
    CreateSampler: c"vkCreateSampler" fn(device: Handle, pCreateInfo: *const SamplerCreateInfo, pAllocator: *const c_void, pSampler: *mut u64) -> i32;
    CreateShaderModule: c"vkCreateShaderModule" fn(device: Handle, pCreateInfo: *const ShaderModuleCreateInfo, pAllocator: *const c_void, pShaderModule: *mut u64) -> i32;
    DestroyShaderModule: c"vkDestroyShaderModule" fn(device: Handle, shaderModule: u64, pAllocator: *const c_void);
    CreatePipelineCache: c"vkCreatePipelineCache" fn(device: Handle, pCreateInfo: *const PipelineCacheCreateInfo, pAllocator: *const c_void, pPipelineCache: *mut u64) -> i32;
    GetPipelineCacheData: c"vkGetPipelineCacheData" fn(device: Handle, pipelineCache: u64, pDataSize: *mut usize, pData: *mut c_void) -> i32;
    CreateGraphicsPipelines: c"vkCreateGraphicsPipelines" fn(device: Handle, pipelineCache: u64, createInfoCount: u32, pCreateInfos: *const GraphicsPipelineCreateInfo, pAllocator: *const c_void, pPipelines: *mut u64) -> i32;
    DestroyPipeline: c"vkDestroyPipeline" fn(device: Handle, pipeline: u64, pAllocator: *const c_void);
    CreatePipelineLayout: c"vkCreatePipelineLayout" fn(device: Handle, pCreateInfo: *const PipelineLayoutCreateInfo, pAllocator: *const c_void, pPipelineLayout: *mut u64) -> i32;
    CreateDescriptorSetLayout: c"vkCreateDescriptorSetLayout" fn(device: Handle, pCreateInfo: *const DescriptorSetLayoutCreateInfo, pAllocator: *const c_void, pSetLayout: *mut u64) -> i32;
    CreateDescriptorPool: c"vkCreateDescriptorPool" fn(device: Handle, pCreateInfo: *const DescriptorPoolCreateInfo, pAllocator: *const c_void, pDescriptorPool: *mut u64) -> i32;
    ResetDescriptorPool: c"vkResetDescriptorPool" fn(device: Handle, descriptorPool: u64, flags: u32) -> i32;
    AllocateDescriptorSets: c"vkAllocateDescriptorSets" fn(device: Handle, pAllocateInfo: *const DescriptorSetAllocateInfo, pDescriptorSets: *mut u64) -> i32;
    UpdateDescriptorSets: c"vkUpdateDescriptorSets" fn(device: Handle, descriptorWriteCount: u32, pDescriptorWrites: *const WriteDescriptorSet, descriptorCopyCount: u32, pDescriptorCopies: *const c_void);
    CreateSwapchainKHR: c"vkCreateSwapchainKHR" fn(device: Handle, pCreateInfo: *const SwapchainCreateInfoKHR, pAllocator: *const c_void, pSwapchain: *mut u64) -> i32;
    DestroySwapchainKHR: c"vkDestroySwapchainKHR" fn(device: Handle, swapchain: u64, pAllocator: *const c_void);
    GetSwapchainImagesKHR: c"vkGetSwapchainImagesKHR" fn(device: Handle, swapchain: u64, pSwapchainImageCount: *mut u32, pSwapchainImages: *mut u64) -> i32;
    AcquireNextImageKHR: c"vkAcquireNextImageKHR" fn(device: Handle, swapchain: u64, timeout: u64, semaphore: u64, fence: u64, pImageIndex: *mut u32) -> i32;
    QueuePresentKHR: c"vkQueuePresentKHR" fn(queue: Handle, pPresentInfo: *const PresentInfoKHR) -> i32;
    CmdPipelineBarrier: c"vkCmdPipelineBarrier" fn(commandBuffer: Handle, srcStageMask: u32, dstStageMask: u32, dependencyFlags: u32, memoryBarrierCount: u32, pMemoryBarriers: *const MemoryBarrier, bufferMemoryBarrierCount: u32, pBufferMemoryBarriers: *const BufferMemoryBarrier, imageMemoryBarrierCount: u32, pImageMemoryBarriers: *const ImageMemoryBarrier);
    CmdCopyBuffer: c"vkCmdCopyBuffer" fn(commandBuffer: Handle, srcBuffer: u64, dstBuffer: u64, regionCount: u32, pRegions: *const BufferCopy);
    CmdCopyBufferToImage: c"vkCmdCopyBufferToImage" fn(commandBuffer: Handle, srcBuffer: u64, dstImage: u64, dstImageLayout: u32, regionCount: u32, pRegions: *const BufferImageCopy);
    CmdCopyImageToBuffer: c"vkCmdCopyImageToBuffer" fn(commandBuffer: Handle, srcImage: u64, srcImageLayout: u32, dstBuffer: u64, regionCount: u32, pRegions: *const BufferImageCopy);
    CmdBlitImage: c"vkCmdBlitImage" fn(commandBuffer: Handle, srcImage: u64, srcImageLayout: u32, dstImage: u64, dstImageLayout: u32, regionCount: u32, pRegions: *const ImageBlit, filter: u32);
    CmdBeginRendering: c"vkCmdBeginRendering" fn(commandBuffer: Handle, pRenderingInfo: *const RenderingInfo);
    CmdEndRendering: c"vkCmdEndRendering" fn(commandBuffer: Handle);
    CmdClearAttachments: c"vkCmdClearAttachments" fn(commandBuffer: Handle, attachmentCount: u32, pAttachments: *const ClearAttachment, rectCount: u32, pRects: *const ClearRect);
    CmdBindPipeline: c"vkCmdBindPipeline" fn(commandBuffer: Handle, pipelineBindPoint: u32, pipeline: u64);
    CmdBindDescriptorSets: c"vkCmdBindDescriptorSets" fn(commandBuffer: Handle, pipelineBindPoint: u32, layout: u64, firstSet: u32, descriptorSetCount: u32, pDescriptorSets: *const u64, dynamicOffsetCount: u32, pDynamicOffsets: *const u32);
    CmdBindVertexBuffers: c"vkCmdBindVertexBuffers" fn(commandBuffer: Handle, firstBinding: u32, bindingCount: u32, pBuffers: *const u64, pOffsets: *const u64);
    CmdBindIndexBuffer: c"vkCmdBindIndexBuffer" fn(commandBuffer: Handle, buffer: u64, offset: u64, indexType: u32);
    CmdDrawIndexed: c"vkCmdDrawIndexed" fn(commandBuffer: Handle, indexCount: u32, instanceCount: u32, firstIndex: u32, vertexOffset: i32, firstInstance: u32);
    CmdSetViewport: c"vkCmdSetViewport" fn(commandBuffer: Handle, firstViewport: u32, viewportCount: u32, pViewports: *const Viewport);
    CmdSetScissor: c"vkCmdSetScissor" fn(commandBuffer: Handle, firstScissor: u32, scissorCount: u32, pScissors: *const Rect2D);
    CmdSetDepthBias: c"vkCmdSetDepthBias" fn(commandBuffer: Handle, depthBiasConstantFactor: f32, depthBiasClamp: f32, depthBiasSlopeFactor: f32);
    CmdSetCullMode: c"vkCmdSetCullMode" fn(commandBuffer: Handle, cullMode: u32);
    CmdSetFrontFace: c"vkCmdSetFrontFace" fn(commandBuffer: Handle, frontFace: u32);
    CmdSetDepthTestEnable: c"vkCmdSetDepthTestEnable" fn(commandBuffer: Handle, depthTestEnable: u32);
    CmdSetDepthWriteEnable: c"vkCmdSetDepthWriteEnable" fn(commandBuffer: Handle, depthWriteEnable: u32);
    CmdSetDepthCompareOp: c"vkCmdSetDepthCompareOp" fn(commandBuffer: Handle, depthCompareOp: u32);
    CmdSetDepthBiasEnable: c"vkCmdSetDepthBiasEnable" fn(commandBuffer: Handle, depthBiasEnable: u32);
    CreateQueryPool: c"vkCreateQueryPool" fn(device: Handle, pCreateInfo: *const QueryPoolCreateInfo, pAllocator: *const c_void, pQueryPool: *mut u64) -> i32;
    GetQueryPoolResults: c"vkGetQueryPoolResults" fn(device: Handle, queryPool: u64, firstQuery: u32, queryCount: u32, dataSize: usize, pData: *mut c_void, stride: u64, flags: u32) -> i32;
    CmdResetQueryPool: c"vkCmdResetQueryPool" fn(commandBuffer: Handle, queryPool: u64, firstQuery: u32, queryCount: u32);
    CmdWriteTimestamp: c"vkCmdWriteTimestamp" fn(commandBuffer: Handle, pipelineStage: u32, queryPool: u64, query: u32);
});
table!(Fault {
    GetDeviceFaultInfoEXT: c"vkGetDeviceFaultInfoEXT" fn(device: Handle, pFaultCounts: *mut DeviceFaultCountsEXT, pFaultInfo: *mut DeviceFaultInfoEXT) -> i32;
});
table!(Trail {
    CmdSetCheckpointNV: c"vkCmdSetCheckpointNV" fn(commandBuffer: Handle, pCheckpointMarker: *const c_void);
    GetQueueCheckpointDataNV: c"vkGetQueueCheckpointDataNV" fn(queue: Handle, pCheckpointDataCount: *mut u32, pCheckpointData: *mut CheckpointDataNV);
});
