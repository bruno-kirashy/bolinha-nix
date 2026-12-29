// "Verificar atualizações": é o único momento em que a Nix usa a internet, e só quando a pessoa clica.
// Pergunta ao GitHub quais versões existem, baixa o Nix.exe, confere se chegou inteiro e troca o arquivo.
// Só enxerga as versões em C#, que têm a marca "csharp-v". As da Nix em Rust ("rust-v") ficam de fora.
using System;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Reflection;
using System.Security.Cryptography;
using System.Text.RegularExpressions;
using System.Threading;
using System.Windows.Forms;

class VersaoNova { public Version Numero; public string Marca, Sha256; }

static class Atualizador
{
    public static string Api = "https://api.github.com/repos/bruno-kirashy/bolinha-nix/releases?per_page=100";
    public static string Versoes = "https://github.com/bruno-kirashy/bolinha-nix/releases";

    static string Antigo { get { return Application.ExecutablePath + ".antigo"; } }
    static string Novo { get { return Application.ExecutablePath + ".novo"; } }

    public static Version Atual { get { return Curta(Assembly.GetExecutingAssembly().GetName().Version); } }
    static Version Curta(Version v) { return new Version(v.Major, v.Minor, Math.Max(0, v.Build)); }

    class Cliente : WebClient
    {
        protected override WebRequest GetWebRequest(Uri u)
        {
            WebRequest r = base.GetWebRequest(u); r.Timeout = 20000;
            var h = r as HttpWebRequest; if (h != null) { h.UserAgent = "Nix"; h.ReadWriteTimeout = 20000; }
            return r;
        }
    }

    // Devolve a maior versão em C# publicada, ou a própria versão atual se não houver nenhuma.
    public static VersaoNova Procurar()
    {
        ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
        string r; using (var c = new Cliente()) r = c.DownloadString(Api);
        if (!Regex.IsMatch(r, "^\\s*\\[.*\\]\\s*$", RegexOptions.Singleline)) throw new InvalidDataException("A resposta do GitHub veio diferente do esperado.");
        var maior = new VersaoNova { Numero = Atual };
        // Cada pedaço vai de uma marca até a próxima. Dentro dos textos, as aspas vêm com uma barra antes e não confundem.
        foreach (string p in Regex.Split(r, "(?=\"tag_name\":)"))
        {
            Match marca = Regex.Match(p, "^\"tag_name\":\\s*\"(csharp-v(\\d+\\.\\d+\\.\\d+))\"");
            Match sha = Regex.Match(p, "\"name\":\\s*\"Nix\\.exe\".*?\"digest\":\\s*\"sha256:([0-9a-f]{64})\"", RegexOptions.Singleline);
            if (!marca.Success || !sha.Success || Regex.IsMatch(p, "\"(draft|prerelease)\":\\s*true")) continue;
            var numero = new Version(marca.Groups[2].Value);
            if (numero > maior.Numero) maior = new VersaoNova { Marca = marca.Groups[1].Value, Numero = numero, Sha256 = sha.Groups[1].Value };
        }
        return maior;
    }

    // Baixa e troca. O Windows deixa mudar o nome de um programa aberto, então o antigo sai da frente e o novo entra no lugar.
    public static void Trocar(VersaoNova v)
    {
        string exe = Application.ExecutablePath;
        try
        {
            using (var c = new Cliente()) c.DownloadFile(Versoes + "/download/" + v.Marca + "/Nix.exe", Novo);
            using (var h = SHA256.Create()) using (Stream s = File.OpenRead(Novo))
                if (BitConverter.ToString(h.ComputeHash(s)).Replace("-", "").ToLowerInvariant() != v.Sha256)
                    throw new InvalidDataException("O arquivo baixado chegou diferente do original.");
            File.Delete(Antigo);
            File.Move(exe, Antigo);
            try { File.Move(Novo, exe); } catch (Exception) { File.Move(Antigo, exe); throw; }
        }
        finally { try { File.Delete(Novo); } catch (Exception) { } }
    }

    public static void AbrirNova()
    {
        using (Process eu = Process.GetCurrentProcess())
            Process.Start(new ProcessStartInfo(Application.ExecutablePath, "--atualizada " + eu.Id) { UseShellExecute = false }).Dispose();
    }

    // Na versão nova: espera a antiga fechar.
    public static void EsperarFechar(string numero)
    {
        int id; if (!int.TryParse(numero, out id)) return;
        try { using (Process p = Process.GetProcessById(id)) p.WaitForExit(15000); } catch (Exception) { }   // já fechou
    }

    public static void Limpar()
    {
        for (int i = 0; i < 10 && File.Exists(Antigo); i++)
            try { File.Delete(Antigo); } catch (Exception) { Thread.Sleep(100); }
    }
}
