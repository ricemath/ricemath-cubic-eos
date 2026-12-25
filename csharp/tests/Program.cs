using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.CubicEos;

namespace RiceMath.CubicEos.Tests;

internal static class Program
{
    private static int failures;

    internal static int Main(string[] args)
    {
        if (args.Length != 3 && args.Length != 4)
        {
            Console.Error.WriteLine("usage: Tests <header> <readme> <fixture_results.tsv>");
            return 2;
        }

        if (args.Length == 4)
        {
            Console.WriteLine(string.Join("\n", UncertainTests.ExampleLines()));
            return 0;
        }

        Run("coverage", () => Coverage(args[0], args[1]));
        Run("replay", () => Replay.Run(args[2]));
        Run("energy flash, critical point and envelope", () => EnergyTests.Run(Path.GetFullPath(Path.Combine(Path.GetDirectoryName(args[0])!, "..", ".."))));
        Run("plain calls", UncertainTests.PlainCalls);
        Run("uncertain behavior", UncertainTests.Behavior);
        Run("uncertain replay", () => UncertainTests.Replay(Path.Combine(Path.GetDirectoryName(args[1])!, "..", "tests", "data", "uncertain_reference.tsv")));
        Run("uncertain readme", () => UncertainTests.Readme(args[1]));
        Run("errors", Errors);
        Run("threads", Threads);
        Console.WriteLine(failures == 0 ? "csharp tests: all passed" : $"csharp tests: {failures} failed");
        return failures == 0 ? 0 : 1;
    }

    internal static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("ok   " + name);
        }
        catch (Exception e)
        {
            failures++;
            Console.WriteLine("FAIL " + name + ": " + e);
        }
    }

    private static void Coverage(string headerPath, string readmePath)
    {
        string header = File.ReadAllText(headerPath);
        string readme = File.ReadAllText(readmePath);
        HashSet<string> methods = typeof(CubicEos).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Select(m => m.Name).ToHashSet();
        MatchCollection found = Regex.Matches(header, @"^(?:int32_t|const char \*)\s*(rm_cubiceos_\w+)\(", RegexOptions.Multiline);
        Check(found.Count > 50, "the header lists too few functions: " + found.Count);
        List<string> missing = new();
        foreach (Match m in found)
        {
            string c = m.Groups[1].Value;
            string stem = c["rm_cubiceos_".Length..];
            if (stem.EndsWith("_f32", StringComparison.Ordinal))
            {
                stem = stem[..^4];
            }

            string pascal = string.Concat(stem.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
            if (methods.Contains(pascal) || methods.Contains(pascal + "F32"))
            {
                continue;
            }

            if (!readme.Contains("`" + c + "`", StringComparison.Ordinal))
            {
                missing.Add(c);
            }
        }

        Check(missing.Count == 0, "no method and no reason in csharp/README.md for: " + string.Join(", ", missing));
    }

    private static void Errors()
    {
        CubicEosException e = Assert<CubicEosException>(() => CubicEos.OmegaA((Family)9));
        Check(e.Kind == ErrorKind.InvalidInput, "kind of a bad family is " + e.Kind);
        Check(e.Position == 0, "position of a bad family is " + e.Position);
        Check(e.Message.Length > 0, "empty message");
        Mixture<double> empty = new(Family.Pr, Array.Empty<Component<double>>());
        CubicEosException e2 = Assert<CubicEosException>(
            () => CubicEos.Pressure(empty, ReadOnlySpan<double>.Empty, 300.0, 1e-3));
        Check(e2.Kind == ErrorKind.InvalidInput, "kind of an empty mixture is " + e2.Kind);
        Check(CubicEos.OmegaA(Family.Pr) > 0.0, "the process must go on after an error");
    }

    internal static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no " + typeof(T).Name + " thrown");
    }

    private static void Threads()
    {
        Component<double> c = new(190.56, 4.599e6, 0.0115);
        double expected = CubicEos.PureA(Family.Pr, c, 150.0);
        int bad = 0;
        Thread[] pool = new Thread[4];
        for (int i = 0; i < pool.Length; i++)
        {
            pool[i] = new Thread(() =>
            {
                for (int k = 0; k < 2000; k++)
                {
                    if (CubicEos.PureA(Family.Pr, c, 150.0) != expected)
                    {
                        Interlocked.Increment(ref bad);
                    }
                }
            });
            pool[i].Start();
        }

        foreach (Thread t in pool)
        {
            t.Join();
        }

        Check(bad == 0, bad + " results differ between threads");
    }
}
