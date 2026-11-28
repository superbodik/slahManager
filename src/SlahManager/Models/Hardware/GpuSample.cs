namespace SlahManager.Models.Hardware;

public sealed record GpuSample(int? Temperature, int? LoadPercent, double? PowerWatts);
