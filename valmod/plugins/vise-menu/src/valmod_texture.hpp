#pragma once
#include <Windows.h>
#include <d3d11.h>
#include <wincodec.h>
#include <wrl/client.h>
#include <vector>

namespace vise_menu {
inline Microsoft::WRL::ComPtr<ID3D11ShaderResourceView> load_valmod_texture(ID3D11Device* device,int asset,float* aspect=nullptr) {
    using Microsoft::WRL::ComPtr;
    ComPtr<ID3D11ShaderResourceView> result;
    HMODULE module=nullptr;
    if(!device || !GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS|GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
        reinterpret_cast<LPCWSTR>(&load_valmod_texture),&module))return result;
    const HRSRC resource=FindResourceW(module,MAKEINTRESOURCEW(asset),RT_RCDATA);
    const DWORD size=resource?SizeofResource(module,resource):0;
    const HGLOBAL loaded=resource?LoadResource(module,resource):nullptr;
    auto* bytes=loaded?static_cast<BYTE*>(LockResource(loaded)):nullptr;
    if(!bytes||!size)return result;
    const HRESULT com=CoInitializeEx(nullptr,COINIT_MULTITHREADED);
    struct ComScope {bool owned;~ComScope(){if(owned)CoUninitialize();}} scope{SUCCEEDED(com)};
    ComPtr<IWICImagingFactory> factory;ComPtr<IWICStream> stream;ComPtr<IWICBitmapDecoder> decoder;
    ComPtr<IWICBitmapFrameDecode> frame;ComPtr<IWICFormatConverter> converter;
    if(FAILED(CoCreateInstance(CLSID_WICImagingFactory,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&factory))) ||
       FAILED(factory->CreateStream(&stream))||FAILED(stream->InitializeFromMemory(bytes,size))||
       FAILED(factory->CreateDecoderFromStream(stream.Get(),nullptr,WICDecodeMetadataCacheOnLoad,&decoder))||
       FAILED(decoder->GetFrame(0,&frame))||FAILED(factory->CreateFormatConverter(&converter))||
       FAILED(converter->Initialize(frame.Get(),GUID_WICPixelFormat32bppRGBA,WICBitmapDitherTypeNone,nullptr,0,WICBitmapPaletteTypeCustom)))return result;
    UINT width=0,height=0;
    if(FAILED(converter->GetSize(&width,&height))||!width||!height||width>4096||height>4096)return result;
    std::vector<BYTE> pixels(static_cast<size_t>(width)*height*4);
    if(FAILED(converter->CopyPixels(nullptr,width*4,static_cast<UINT>(pixels.size()),pixels.data())))return result;
    D3D11_TEXTURE2D_DESC desc{};desc.Width=width;desc.Height=height;desc.MipLevels=1;desc.ArraySize=1;
    desc.Format=DXGI_FORMAT_R8G8B8A8_UNORM;desc.SampleDesc.Count=1;desc.Usage=D3D11_USAGE_IMMUTABLE;desc.BindFlags=D3D11_BIND_SHADER_RESOURCE;
    D3D11_SUBRESOURCE_DATA data{};data.pSysMem=pixels.data();data.SysMemPitch=width*4;
    ComPtr<ID3D11Texture2D> texture;
    if(SUCCEEDED(device->CreateTexture2D(&desc,&data,&texture))&&SUCCEEDED(device->CreateShaderResourceView(texture.Get(),nullptr,&result))&&aspect)*aspect=static_cast<float>(width)/height;
    return result;
}
}
