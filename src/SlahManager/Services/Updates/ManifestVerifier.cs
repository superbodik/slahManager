using System.Security.Cryptography;

namespace SlahManager.Services.Updates;

public static class ManifestVerifier
{
    private const int CoordinateLength = 32;

    public static bool IsAuthentic(byte[] manifest, byte[] signature)
    {
        var key = Convert.FromBase64String(UpdateSource.PublicKey);
        if (key.Length != CoordinateLength * 2 || signature.Length != CoordinateLength * 2)
        {
            return false;
        }

        using var ecdsa = ECDsa.Create(new ECParameters
        {
            Curve = ECCurve.NamedCurves.nistP256,
            Q = new ECPoint { X = key[..CoordinateLength], Y = key[CoordinateLength..] }
        });

        return ecdsa.VerifyData(manifest, signature, HashAlgorithmName.SHA256);
    }
}
