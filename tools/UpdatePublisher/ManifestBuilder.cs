using System.Diagnostics;
using System.Security.Cryptography;
using System.Text.Encodings.Web;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace UpdatePublisher;

public static class ManifestBuilder
{
    private const string PatchPrefix = "patch.";

    private static readonly JsonSerializerOptions Output = new()
    {
        WriteIndented = true,
        Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping
    };

    public static (JsonObject Manifest, string Version) Build(PublishOptions options)
    {
        var info = FileVersionInfo.GetVersionInfo(options.AppPath);
        var version = $"{info.FileMajorPart}.{info.FileMinorPart}.{info.FileBuildPart}";
        var bytes = File.ReadAllBytes(options.AppPath);

        var notes = new JsonObject();
        foreach (var (language, text) in options.Notes)
        {
            notes[language] = text;
        }

        var app = new JsonObject
        {
            ["version"] = version,
            ["url"] = $"{options.BaseUrl}/app/SlahManager-{version}.exe",
            ["sha256"] = Convert.ToHexString(SHA256.HashData(bytes)),
            ["size"] = bytes.LongLength,
            ["notes"] = notes
        };

        var manifest = new JsonObject
        {
            ["schema"] = 1,
            ["issued"] = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ"),
            ["app"] = app,
            ["patches"] = LoadPatches(options.PatchesFolder)
        };

        return (manifest, version);
    }

    public static byte[] Serialize(JsonObject manifest) => JsonSerializer.SerializeToUtf8Bytes(manifest, Output);

    private static JsonArray LoadPatches(string folder)
    {
        var patches = new JsonArray();
        var ids = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

        if (!Directory.Exists(folder))
        {
            return patches;
        }

        foreach (var file in Directory.GetFiles(folder, "*.json").Order(StringComparer.OrdinalIgnoreCase))
        {
            var items = JsonNode.Parse(File.ReadAllText(file))?.AsArray()
                ?? throw new InvalidDataException($"{file} is not a JSON array.");

            foreach (var item in items.ToList())
            {
                var id = item?["id"]?.GetValue<string>() ?? throw new InvalidDataException($"A patch in {file} has no id.");
                if (!id.StartsWith(PatchPrefix, StringComparison.Ordinal))
                {
                    throw new InvalidDataException($"Patch id {id} must start with {PatchPrefix}");
                }

                if (!ids.Add(id))
                {
                    throw new InvalidDataException($"Patch id {id} is used twice.");
                }

                items.Remove(item);
                patches.Add(item);
            }
        }

        return patches;
    }
}
