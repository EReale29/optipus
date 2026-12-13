// Optipus from C# through P/Invoke. SPDX-License-Identifier: MIT OR Apache-2.0
using System;
using System.Runtime.InteropServices;

[StructLayout(LayoutKind.Sequential)]
struct CullStats
{
    public uint CellsTested, CellsRejected, CellsAccepted, ObjectsTested, Visible;
}

static class Native
{
    const string Lib = "optipus_ffi"; // optipus_ffi.dll, liboptipus_ffi.so or .dylib

    [DllImport(Lib)] public static extern IntPtr optipus_grid_new(float cellSize);
    [DllImport(Lib)] public static extern void optipus_grid_free(IntPtr grid);
    [DllImport(Lib)] [return: MarshalAs(UnmanagedType.U1)]
    public static extern bool optipus_grid_insert(IntPtr grid, uint id, float[] min, float[] max);
    [DllImport(Lib)]
    public static extern UIntPtr optipus_grid_query(IntPtr grid, float[] viewProj,
        [MarshalAs(UnmanagedType.U1)] bool depthZeroToOne, uint[] output, UIntPtr capacity, out CullStats stats);
    [DllImport(Lib)] public static extern IntPtr optipus_version();
}

static class Program
{
    static int Main()
    {
        IntPtr grid = Native.optipus_grid_new(0.25f);
        if (grid == IntPtr.Zero) return 1;
        try
        {
            uint id = 0;
            for (int x = 0; x < 100; x++)
                for (int y = 0; y < 100; y++, id++)
                {
                    float fx = -2f + x * 0.04f, fy = -2f + y * 0.04f;
                    Native.optipus_grid_insert(grid, id, new[] { fx, fy, 0.45f }, new[] { fx + 0.01f, fy + 0.01f, 0.55f });
                }
            float[] identity = { 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1 };
            var visible = new uint[id];
            ulong n = (ulong)Native.optipus_grid_query(grid, identity, true, visible, (UIntPtr)visible.Length, out var stats);
            Console.WriteLine($"optipus {Marshal.PtrToStringAnsi(Native.optipus_version())}");
            Console.WriteLine($"objects: {id}, visible: {n}, tested one by one: {stats.ObjectsTested}");
            return n == stats.Visible ? 0 : 2;
        }
        finally
        {
            Native.optipus_grid_free(grid);
        }
    }
}
