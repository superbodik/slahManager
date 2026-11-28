using System.Globalization;
using SlahManager.Infrastructure.Processes;
using SlahManager.Models.Hardware;

namespace SlahManager.Services.Hardware;

public static class NvidiaSmi
{
    private static readonly string ToolPath = Path.Combine(Environment.SystemDirectory, "nvidia-smi.exe");

    public static bool IsAvailable => File.Exists(ToolPath);

    public static GpuSample? Read()
    {
        if (!IsAvailable)
        {
            return null;
        }

        try
        {
            var result = ProcessRunner.Run(ToolPath, ["--query-gpu=temperature.gpu,utilization.gpu,power.draw", "--format=csv,noheader,nounits"]);
            if (result.ExitCode != 0)
            {
                return null;
            }

            var fields = result.Output.Split('\n')[0].Split(',').Select(field => field.Trim()).ToArray();
            if (fields.Length < 3)
            {
                return null;
            }

            return new GpuSample(
                Parse(fields[0]) is { } temperature ? (int)Math.Round(temperature) : null,
                Parse(fields[1]) is { } load ? (int)Math.Round(load) : null,
                Parse(fields[2]));
        }
        catch (Exception)
        {
            return null;
        }
    }

    private static double? Parse(string text) =>
        double.TryParse(text, NumberStyles.Float, CultureInfo.InvariantCulture, out var value) ? value : null;
}
