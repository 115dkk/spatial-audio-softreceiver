# Reads one of our endpoints' device format, mix format and shared default.
# On Windows 11 build 26300 the output's Format list can select MAT. Request
# that device format directly so the CI runner can trace the audio service
# even when the spatial sound API (spatial-format.ps1) refuses the choice.
# CI only: it changes an audio setting. Without -Set or -Reset it only reads.
#
#   .\tools\ci\device-format.ps1 -Endpoint 0
#   .\tools\ci\device-format.ps1 -Endpoint 0 -Set mat21
#   .\tools\ci\device-format.ps1 -Endpoint 0 -Set mat21-profile4 -Plain
#   .\tools\ci\device-format.ps1 -Endpoint 0 -Set mat20
#   .\tools\ci\device-format.ps1 -Endpoint 0 -Reset
#
# -Plain omits the IEC 61937 extension. Prints one JSON object, including
# HRESULTs and the readback even on rejection, rather than failing the job.
param(
    [int] $Endpoint = 0,
    [string] $Set = '',
    [switch] $Plain,
    [switch] $Reset
)
$ErrorActionPreference = 'Stop'

function Add-ProbeError([string] $message) {
    if ($result.error) { $result.error += "; $message" } else { $result.error = $message }
}

function Read-Formats([string] $stage) {
    $snapshot = [ordered]@{ device_format = $null; mix_format = $null; shared_default = $null; hresults = [ordered]@{} }
    foreach ($field in 'device_format', 'mix_format', 'shared_default') {
        try {
            $hr = 0
            $invalid = $null
            $snapshot[$field] = $policy.Read($field, [ref]$hr, [ref]$invalid)
            $code = '0x{0:X8}' -f $hr
            $snapshot.hresults[$field] = $code
            if ($hr -lt 0) { Add-ProbeError "$stage.$field returned $code" }
            if ($invalid) { Add-ProbeError "${stage}.${field}: $invalid" }
        } catch {
            $e = $_.Exception.GetBaseException()
            Add-ProbeError ('{0}.{1}: {2} (0x{3:X8})' -f $stage, $field, $e.Message, $e.HResult)
        }
    }
    $snapshot
}

$result = [ordered]@{ endpoint = $Endpoint; mmdevice_id = $null; before = $null; set = $null; after = $null; error = $null }
$policy = $null
try {
    [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
    if ($Reset -and $Set) { throw 'use either -Set or -Reset' }
    if ($Plain -and -not $Set) { throw '-Plain requires -Set' }
    if ($Set -and $Set -notin 'mat21', 'mat21-profile4', 'mat20', 'default0', 'default1', 'default2') { throw 'unknown MAT format' }
    . (Join-Path $PSScriptRoot 'endpoints.ps1')
    $ours = @(Get-SpatialEndpoints | Where-Object { $_.endpoint -eq $Endpoint })
    if ($ours.Count -ne 1) { throw "expected one endpoint $Endpoint of our driver, found $($ours.Count)" }
    $result.mmdevice_id = $ours[0].id

    if (-not ('SsrDeviceFormat' -as [type])) {
        Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Runtime.InteropServices;

public sealed class SsrDeviceFormat : IDisposable {
    // Undocumented. First four slots after IUnknown; see ssr-sys/src/host.rs
    // and https://github.com/frgnca/AudioDeviceCmdlets/blob/master/SOURCE/IPolicyConfig.cs
    // ppFormat points to a pointer, not a caller-allocated WAVEFORMATEX.
    [ComImport, Guid("870af99c-171d-4f9e-af0d-e63df40c2bc9")]
    class PolicyConfigClient { }
    [ComImport, Guid("f8679f50-850a-41cf-9c72-430f290290c8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IPolicyConfig {
        [PreserveSig] int GetMixFormat([MarshalAs(UnmanagedType.LPWStr)] string id, out IntPtr format);
        [PreserveSig] int GetDeviceFormat([MarshalAs(UnmanagedType.LPWStr)] string id,
            [MarshalAs(UnmanagedType.Bool)] bool bDefault, out IntPtr format);
        [PreserveSig] int ResetDeviceFormat([MarshalAs(UnmanagedType.LPWStr)] string id);
        [PreserveSig] int SetDeviceFormat([MarshalAs(UnmanagedType.LPWStr)] string id,
            IntPtr pEndpointFormat, IntPtr MixFormat);
    }
    readonly string id;
    readonly IPolicyConfig policy;
    IntPtr mix;
    public SsrDeviceFormat(string endpointId) {
        id = endpointId;
        policy = (IPolicyConfig)new PolicyConfigClient();
    }

    // https://learn.microsoft.com/en-us/windows/win32/coreaudio/representing-formats-for-iec-61937-transmissions
    // ksmedia.h / mmreg.h: 18 bytes of WAVEFORMATEX, 22 more for EXTENSIBLE,
    // then optionally three DWORDs describing the content, not the carrier.
    public static byte[] BuildMat(string name, bool plain) {
        int subtype;
        switch (name.ToLowerInvariant()) {
            case "mat20": subtype = 0x010c; break;
            case "mat21": subtype = 0x030c; break;
            case "mat21-profile4": subtype = 0x070c; break;
            default: throw new ArgumentException("unknown MAT format");
        }
        using (var stream = new MemoryStream())
        using (var w = new BinaryWriter(stream)) {
            w.Write((ushort)0xfffe); // WAVE_FORMAT_EXTENSIBLE
            w.Write((ushort)8);
            w.Write(192000);
            w.Write(192000 * 16);
            w.Write((ushort)16); // block alignment
            w.Write((ushort)16); // bits per sample
            w.Write((ushort)(plain ? 22 : 34));
            w.Write((ushort)16); // valid bits
            w.Write(0x63f); // 7.1 surround as proposed by Settings on build 26300
            w.Write(new Guid(subtype, 0x0cea, 0x0010, 0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71).ToByteArray());
            if (!plain) {
                // Assume 48 kHz, 8-channel content for the spatial probe.
                w.Write(48000); // dwEncodedSamplesPerSec
                w.Write(8);     // dwEncodedChannelCount
                w.Write(0);     // dwAverageBytesPerSec (ignored for MAT)
            }
            return stream.ToArray();
        }
    }

    public sealed class Format {
        public string subformat, mask;
        public int channels, rate, bits, valid_bits, cb_size;
    }
    public static Format Describe(IntPtr p) {
        if (p == IntPtr.Zero) throw new InvalidDataException("missing WAVEFORMATEX");
        var f = new Format();
        ushort tag = (ushort)Marshal.ReadInt16(p, 0);
        f.channels = (ushort)Marshal.ReadInt16(p, 2);
        f.rate = Marshal.ReadInt32(p, 4);
        f.bits = (ushort)Marshal.ReadInt16(p, 14);
        f.cb_size = (ushort)Marshal.ReadInt16(p, 16);
        if (tag == 0xfffe) {
            if (f.cb_size < 22) throw new InvalidDataException("short WAVEFORMATEXTENSIBLE");
            f.valid_bits = (ushort)Marshal.ReadInt16(p, 18);
            f.mask = "0x" + Marshal.ReadInt32(p, 20).ToString("x");
            f.subformat = ((Guid)Marshal.PtrToStructure(IntPtr.Add(p, 24), typeof(Guid))).ToString("B");
        } else {
            f.valid_bits = f.bits;
            f.mask = "0x0";
            f.subformat = "{" + tag.ToString("x8") + "-0000-0010-8000-00aa00389b71}";
        }
        return f;
    }

    public Format Read(string field, out int hr, out string invalid) {
        invalid = null;
        IntPtr p = IntPtr.Zero;
        try {
            if (field == "mix_format") {
                FreeMix();
                hr = policy.GetMixFormat(id, out p);
            } else {
                hr = policy.GetDeviceFormat(id, field == "shared_default", out p);
            }
            if (hr < 0) return null;
            // Report a malformed result separately from the getter's HRESULT.
            Format format;
            try { format = Describe(p); }
            catch (InvalidDataException e) { invalid = e.Message; return null; }
            if (field == "mix_format") {
                // Keep the complete, unmodified result alive through SetDeviceFormat.
                mix = p;
                p = IntPtr.Zero;
            }
            return format;
        } finally { Marshal.FreeCoTaskMem(p); }
    }
    public int Set(string name, bool plain) {
        if (mix == IntPtr.Zero) throw new InvalidOperationException("no pre-change mix format; SetDeviceFormat skipped");
        byte[] bytes = BuildMat(name, plain);
        IntPtr p = Marshal.AllocCoTaskMem(bytes.Length);
        try {
            Marshal.Copy(bytes, 0, p, bytes.Length);
            return policy.SetDeviceFormat(id, p, mix);
        } finally { Marshal.FreeCoTaskMem(p); }
    }
    public int Reset() { return policy.ResetDeviceFormat(id); }
    // mixture: 0 the mix format as it is, 1 the default itself, 2 none
    public int SetDefault(int mixture) {
        IntPtr p = IntPtr.Zero;
        try {
            int hr = policy.GetDeviceFormat(id, true, out p);
            if (hr < 0) return hr;
            return policy.SetDeviceFormat(id, p, mixture == 0 ? mix : mixture == 1 ? p : IntPtr.Zero);
        } finally { Marshal.FreeCoTaskMem(p); }
    }
    void FreeMix() {
        Marshal.FreeCoTaskMem(mix);
        mix = IntPtr.Zero;
    }
    public void Dispose() {
        FreeMix();
        Marshal.ReleaseComObject(policy);
    }
}
'@
    }
    $policy = [SsrDeviceFormat]::new($result.mmdevice_id)
    $result.before = Read-Formats 'before'
    if ($Set -or $Reset) {
        $name = if ($Reset) { 'reset' } else { $Set.ToLowerInvariant() }
        $result.set = [ordered]@{ format = $name; hresult = $null; message = $null }
        try {
            $hr = if ($Reset) { $policy.Reset() } elseif ($name -match '^default(\d)$') { $policy.SetDefault([int]$Matches[1]) } else { $policy.Set($name, $Plain.IsPresent) }
            $result.set.hresult = '0x{0:X8}' -f $hr
            if ($hr -lt 0) {
                $result.set.message = [Runtime.InteropServices.Marshal]::GetExceptionForHR($hr, [IntPtr]::new(-1)).Message
            } else { $result.set.message = if ($hr -eq 0) { 'S_OK' } else { 'success' } }
        } catch {
            $e = $_.Exception.GetBaseException()
            $result.set.message = $e.Message
            Add-ProbeError ('{0}: {1} (0x{2:X8})' -f $name, $e.Message, $e.HResult)
        }
    }
    $result.after = Read-Formats 'after'
} catch {
    $e = $_.Exception.GetBaseException()
    Add-ProbeError ('{0} (0x{1:X8})' -f $e.Message, $e.HResult)
} finally {
    if ($policy) {
        try { $policy.Dispose() } catch {
            $e = $_.Exception.GetBaseException()
            Add-ProbeError ('Dispose: {0} (0x{1:X8})' -f $e.Message, $e.HResult)
        }
    }
}
ConvertTo-Json -InputObject $result -Depth 5 -Compress
exit 0
