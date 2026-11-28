using System.Text.Json;
using SlahManager.Infrastructure;
using SlahManager.Models.Boost;

namespace SlahManager.Services.Boost;

public sealed class TrafficJournalStore
{
    public TrafficJournal? Load()
    {
        if (!File.Exists(AppPaths.TrafficJournal))
        {
            return null;
        }

        try
        {
            return JsonSerializer.Deserialize<TrafficJournal>(File.ReadAllText(AppPaths.TrafficJournal), JsonSettings.Options);
        }
        catch (Exception exception)
        {
            Logger.Error("Could not read the traffic journal", exception);
            return null;
        }
    }

    public void Save(TrafficJournal journal)
    {
        Directory.CreateDirectory(AppPaths.DataRoot);
        File.WriteAllText(AppPaths.TrafficJournal, JsonSerializer.Serialize(journal, JsonSettings.Options));
    }

    public void Delete()
    {
        if (File.Exists(AppPaths.TrafficJournal))
        {
            File.Delete(AppPaths.TrafficJournal);
        }
    }
}
