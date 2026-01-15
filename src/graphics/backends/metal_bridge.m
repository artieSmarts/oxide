#import <Metal/Metal.h>
#import <Foundation/Foundation.h>

// Bridge functions to expose Metal Objective-C APIs as C functions
// This allows Rust FFI to work without external dependencies

void* MTLCreateSystemDefaultDevice_bridge(void) {
    id<MTLDevice> device = MTLCreateSystemDefaultDevice();
    return (__bridge_retained void*)device;
}

void* MTLDevice_newCommandQueue_bridge(void* device) {
    id<MTLDevice> mtlDevice = (__bridge id<MTLDevice>)device;
    id<MTLCommandQueue> queue = [mtlDevice newCommandQueue];
    return (__bridge_retained void*)queue;
}

void* MTLDevice_newBufferWithLength_bridge(void* device, unsigned long length, unsigned int options) {
    id<MTLDevice> mtlDevice = (__bridge id<MTLDevice>)device;
    id<MTLBuffer> buffer = [mtlDevice newBufferWithLength:length options:options];
    return (__bridge_retained void*)buffer;
}

void* MTLDevice_newBufferWithBytes_bridge(void* device, const void* bytes, unsigned long length, unsigned int options) {
    id<MTLDevice> mtlDevice = (__bridge id<MTLDevice>)device;
    id<MTLBuffer> buffer = [mtlDevice newBufferWithBytes:bytes length:length options:options];
    return (__bridge_retained void*)buffer;
}

void* MTLBuffer_contents_bridge(void* buffer) {
    id<MTLBuffer> mtlBuffer = (__bridge id<MTLBuffer>)buffer;
    return [mtlBuffer contents];
}

void* MTLCommandQueue_commandBuffer_bridge(void* queue) {
    id<MTLCommandQueue> mtlQueue = (__bridge id<MTLCommandQueue>)queue;
    id<MTLCommandBuffer> buffer = [mtlQueue commandBuffer];
    return (__bridge_retained void*)buffer;
}

void* MTLCommandBuffer_computeCommandEncoder_bridge(void* commandBuffer) {
    id<MTLCommandBuffer> cmdBuf = (__bridge id<MTLCommandBuffer>)commandBuffer;
    id<MTLComputeCommandEncoder> encoder = [cmdBuf computeCommandEncoder];
    return (__bridge_retained void*)encoder;
}

void MTLComputeCommandEncoder_setBuffer_bridge(void* encoder, void* buffer, unsigned long offset, unsigned int index) {
    id<MTLComputeCommandEncoder> mtlEncoder = (__bridge id<MTLComputeCommandEncoder>)encoder;
    id<MTLBuffer> mtlBuffer = (__bridge id<MTLBuffer>)buffer;
    [mtlEncoder setBuffer:mtlBuffer offset:offset atIndex:index];
}

void MTLComputeCommandEncoder_endEncoding_bridge(void* encoder) {
    id<MTLComputeCommandEncoder> mtlEncoder = (__bridge id<MTLComputeCommandEncoder>)encoder;
    [mtlEncoder endEncoding];
}

void MTLCommandBuffer_commit_bridge(void* commandBuffer) {
    id<MTLCommandBuffer> cmdBuf = (__bridge id<MTLCommandBuffer>)commandBuffer;
    [cmdBuf commit];
}

void MTLCommandBuffer_waitUntilCompleted_bridge(void* commandBuffer) {
    id<MTLCommandBuffer> cmdBuf = (__bridge id<MTLCommandBuffer>)commandBuffer;
    [cmdBuf waitUntilCompleted];
}

// Ray Tracing Bridge Functions

void* MTLPrimitiveAccelerationStructureDescriptor_descriptor(void) {
    if (@available(macOS 11.0, *)) {
        return (__bridge_retained void*)[MTLPrimitiveAccelerationStructureDescriptor descriptor];
    }
    return NULL;
}

void* MTLAccelerationStructureTriangleGeometryDescriptor_descriptor(void) {
    if (@available(macOS 11.0, *)) {
        return (__bridge_retained void*)[MTLAccelerationStructureTriangleGeometryDescriptor descriptor];
    }
    return NULL;
}

void MTLAccelerationStructureTriangleGeometryDescriptor_setVertexBuffer(void* descriptor, void* buffer) {
    if (@available(macOS 11.0, *)) {
        MTLAccelerationStructureTriangleGeometryDescriptor* desc = (__bridge MTLAccelerationStructureTriangleGeometryDescriptor*)descriptor;
        id<MTLBuffer> buf = (__bridge id<MTLBuffer>)buffer;
        desc.vertexBuffer = buf;
    }
}

void MTLAccelerationStructureTriangleGeometryDescriptor_setVertexBufferOffset(void* descriptor, unsigned long offset) {
    if (@available(macOS 11.0, *)) {
        MTLAccelerationStructureTriangleGeometryDescriptor* desc = (__bridge MTLAccelerationStructureTriangleGeometryDescriptor*)descriptor;
        desc.vertexBufferOffset = offset;
    }
}

void MTLAccelerationStructureTriangleGeometryDescriptor_setVertexStride(void* descriptor, unsigned long stride) {
    if (@available(macOS 11.0, *)) {
        MTLAccelerationStructureTriangleGeometryDescriptor* desc = (__bridge MTLAccelerationStructureTriangleGeometryDescriptor*)descriptor;
        desc.vertexStride = stride;
    }
}

void MTLAccelerationStructureTriangleGeometryDescriptor_setIndexBuffer(void* descriptor, void* buffer) {
    if (@available(macOS 11.0, *)) {
        MTLAccelerationStructureTriangleGeometryDescriptor* desc = (__bridge MTLAccelerationStructureTriangleGeometryDescriptor*)descriptor;
        id<MTLBuffer> buf = (__bridge id<MTLBuffer>)buffer;
        desc.indexBuffer = buf;
    }
}

void MTLAccelerationStructureTriangleGeometryDescriptor_setIndexBufferOffset(void* descriptor, unsigned long offset) {
    if (@available(macOS 11.0, *)) {
        MTLAccelerationStructureTriangleGeometryDescriptor* desc = (__bridge MTLAccelerationStructureTriangleGeometryDescriptor*)descriptor;
        desc.indexBufferOffset = offset;
    }
}

void MTLAccelerationStructureTriangleGeometryDescriptor_setTriangleCount(void* descriptor, unsigned long count) {
    if (@available(macOS 11.0, *)) {
        MTLAccelerationStructureTriangleGeometryDescriptor* desc = (__bridge MTLAccelerationStructureTriangleGeometryDescriptor*)descriptor;
        desc.triangleCount = count;
    }
}

void MTLPrimitiveAccelerationStructureDescriptor_setGeometryDescriptors(void* descriptor, void* geometries) {
    if (@available(macOS 11.0, *)) {
        MTLPrimitiveAccelerationStructureDescriptor* desc = (__bridge MTLPrimitiveAccelerationStructureDescriptor*)descriptor;
        NSArray* geomArray = (__bridge NSArray*)geometries;
        desc.geometryDescriptors = geomArray;
    }
}

void* MTLDevice_newAccelerationStructureWithDescriptor(void* device, void* descriptor) {
    if (@available(macOS 11.0, *)) {
        id<MTLDevice> mtlDevice = (__bridge id<MTLDevice>)device;
        MTLAccelerationStructureDescriptor* desc = (__bridge MTLAccelerationStructureDescriptor*)descriptor;
        id<MTLAccelerationStructure> accel = [mtlDevice newAccelerationStructureWithDescriptor:desc];
        return (__bridge_retained void*)accel;
    }
    return NULL;
}

void* MTLCommandBuffer_accelerationStructureCommandEncoder(void* commandBuffer) {
    if (@available(macOS 11.0, *)) {
        id<MTLCommandBuffer> cmdBuf = (__bridge id<MTLCommandBuffer>)commandBuffer;
        id<MTLAccelerationStructureCommandEncoder> encoder = [cmdBuf accelerationStructureCommandEncoder];
        return (__bridge_retained void*)encoder;
    }
    return NULL;
}

void MTLAccelerationStructureCommandEncoder_buildAccelerationStructure(void* encoder, void* accelerationStructure, void* descriptor, void* scratchBuffer, unsigned long scratchBufferOffset) {
    if (@available(macOS 11.0, *)) {
        id<MTLAccelerationStructureCommandEncoder> enc = (__bridge id<MTLAccelerationStructureCommandEncoder>)encoder;
        id<MTLAccelerationStructure> accel = (__bridge id<MTLAccelerationStructure>)accelerationStructure;
        MTLAccelerationStructureDescriptor* desc = (__bridge MTLAccelerationStructureDescriptor*)descriptor;
        id<MTLBuffer> scratch = (__bridge id<MTLBuffer>)scratchBuffer;
        
        [enc buildAccelerationStructure:accel descriptor:desc scratchBuffer:scratch scratchBufferOffset:scratchBufferOffset];
    }
}

void MTLAccelerationStructureCommandEncoder_endEncoding(void* encoder) {
    if (@available(macOS 11.0, *)) {
        id<MTLAccelerationStructureCommandEncoder> enc = (__bridge id<MTLAccelerationStructureCommandEncoder>)encoder;
        [enc endEncoding];
    }
}

// Compute Pipeline Bridge Functions

void* MTLDevice_newLibraryWithSource(void* device, const char* source, void* options) {
    id<MTLDevice> mtlDevice = (__bridge id<MTLDevice>)device;
    NSString* src = [NSString stringWithUTF8String:source];
    NSError* error = nil;
    id<MTLLibrary> library = [mtlDevice newLibraryWithSource:src options:(__bridge MTLCompileOptions*)options error:&error];
    
    if (error) {
        NSLog(@"Shader compilation error: %@", [error localizedDescription]);
        return NULL;
    }
    
    return (__bridge_retained void*)library;
}

void* MTLLibrary_newFunctionWithName(void* library, const char* functionName) {
    id<MTLLibrary> lib = (__bridge id<MTLLibrary>)library;
    NSString* name = [NSString stringWithUTF8String:functionName];
    id<MTLFunction> function = [lib newFunctionWithName:name];
    return (__bridge_retained void*)function;
}

void* MTLDevice_newComputePipelineStateWithFunction(void* device, void* function) {
    id<MTLDevice> mtlDevice = (__bridge id<MTLDevice>)device;
    id<MTLFunction> func = (__bridge id<MTLFunction>)function;
    NSError* error = nil;
    id<MTLComputePipelineState> pipeline = [mtlDevice newComputePipelineStateWithFunction:func error:&error];
    
    if (error) {
        NSLog(@"Compute pipeline creation error: %@", [error localizedDescription]);
        return NULL;
    }
    
    return (__bridge_retained void*)pipeline;
}

void MTLComputeCommandEncoder_setComputePipelineState(void* encoder, void* pipeline) {
    id<MTLComputeCommandEncoder> enc = (__bridge id<MTLComputeCommandEncoder>)encoder;
    id<MTLComputePipelineState> pipe = (__bridge id<MTLComputePipelineState>)pipeline;
    [enc setComputePipelineState:pipe];
}

void MTLComputeCommandEncoder_dispatchThreadgroups(void* encoder, MTLSize threadgroupsPerGrid, MTLSize threadsPerThreadgroup) {
    id<MTLComputeCommandEncoder> enc = (__bridge id<MTLComputeCommandEncoder>)encoder;
    [enc dispatchThreadgroups:threadgroupsPerGrid threadsPerThreadgroup:threadsPerThreadgroup];
}

void MTLComputeCommandEncoder_dispatchThreads(void* encoder, MTLSize threadsPerGrid, MTLSize threadsPerThreadgroup) {
    if (@available(macOS 10.13, *)) {
        id<MTLComputeCommandEncoder> enc = (__bridge id<MTLComputeCommandEncoder>)encoder;
        [enc dispatchThreads:threadsPerGrid threadsPerThreadgroup:threadsPerThreadgroup];
    }
}

