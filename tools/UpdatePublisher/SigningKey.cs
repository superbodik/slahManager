using System.Security.Cryptography;
using System.Text.Json;

namespace UpdatePublisher;

public static class SigningKey
{
    public static ECDsa Load(string path)
    {
        using var document = JsonDocument.Parse(File.ReadAllText(path));
        var root = document.RootElement;

        return ECDsa.Create(new ECParameters
        {
            Curve = ECCurve.NamedCurves.nistP256,
            D = Convert.FromBase64String(root.GetProperty("d").GetString()!),
            Q = new ECPoint
            {
                X = Convert.FromBase64String(root.GetProperty("x").GetString()!),
                Y = Convert.FromBase64String(root.GetProperty("y").GetString()!)
            }
        });
    }

    public static string PublicKey(ECDsa key)
    {
        var parameters = key.ExportParameters(false);
        return Convert.ToBase64String([.. parameters.Q.X!, .. parameters.Q.Y!]);
    }
}
