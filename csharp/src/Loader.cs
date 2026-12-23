// Finds the native library: RICEMATH_PADIC_LIB, then the package, then the system search.
using System;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Padic;

internal static class Loader
{
    internal const string Variable = "RICEMATH_PADIC_LIB";

    internal static string FileName =>
        RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "ricemath_padic_capi.dll"
        : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "libricemath_padic_capi.dylib"
        : "libricemath_padic_capi.so";

    internal static string Describe() =>
        $"cannot load the native library; set {Variable} to the full path of {FileName}, or place {FileName} in the runtimes folder of the package or in a system library folder";

    [ModuleInitializer]
    internal static void Install()
    {
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

    internal static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return IntPtr.Zero;
        }

        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out IntPtr h))
            {
                return h;
            }

            throw new DllNotFoundException($"{Variable} is {env} but that file cannot be loaded; it must be {FileName}");
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        string baseDir = Path.GetDirectoryName(assembly.Location) ?? AppContext.BaseDirectory;
        foreach (string dir in new[] { Path.Combine(baseDir, "runtimes", rid, "native"), baseDir, AppContext.BaseDirectory })
        {
            string candidate = Path.Combine(dir, FileName);
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr h))
            {
                return h;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException(Describe());
    }
}
