namespace UpdatePublisher;

public sealed class PublishOptions
{
    public string AppPath { get; private set; } = Path.Combine("release", "SlahManager.exe");

    public string PatchesFolder { get; private set; } = Path.Combine("updates", "patches");

    public string OutputFolder { get; private set; } = Path.Combine("updates", "out");

    public string SigningKey { get; private set; } = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".slahmanager", "update-signing-key.json");

    public string BaseUrl { get; private set; } = "https://slahmanager.pp.ua/updates";

    public string Server { get; private set; } = Environment.GetEnvironmentVariable("SLAHMANAGER_SERVER") ?? string.Empty;

    public string? SshKey { get; private set; }

    public string RemoteRoot { get; private set; } = "/var/www/slahmanager/updates";

    public Dictionary<string, string> Notes { get; } = [];

    public bool Upload { get; private set; } = true;

    public static PublishOptions Parse(string[] args)
    {
        var options = new PublishOptions();

        for (var i = 0; i < args.Length; i++)
        {
            var name = args[i];
            string Next() => i + 1 < args.Length ? args[++i] : throw new ArgumentException($"Missing value for {name}");

            switch (name)
            {
                case "--app": options.AppPath = Next(); break;
                case "--patches": options.PatchesFolder = Next(); break;
                case "--out": options.OutputFolder = Next(); break;
                case "--signing-key": options.SigningKey = Next(); break;
                case "--base-url": options.BaseUrl = Next().TrimEnd('/'); break;
                case "--server": options.Server = Next(); break;
                case "--ssh-key": options.SshKey = Next(); break;
                case "--remote-root": options.RemoteRoot = Next().TrimEnd('/'); break;
                case "--notes-en": options.Notes["en"] = Next(); break;
                case "--notes-ru": options.Notes["ru"] = Next(); break;
                case "--no-upload": options.Upload = false; break;
                default: throw new ArgumentException($"Unknown option {name}");
            }
        }

        return options;
    }
}
