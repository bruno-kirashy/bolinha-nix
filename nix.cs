// Nix: a bolinha que reage à voz da assistente no app do Claude.
// Só lê o medidor de volume que o próprio Windows mantém para cada programa.
// Não captura, não grava, não transcreve e não envia áudio. Não usa IA, e só usa a internet quando a pessoa clica em "Verificar atualizações" (atualizar.cs).
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Globalization;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Speech.AudioFormat;
using System.Speech.Synthesis;
using System.Text;
using System.Threading;
using System.Windows.Forms;
using Microsoft.Win32;

[assembly: AssemblyTitle("Nix")]
[assembly: AssemblyProduct("Nix")]
[assembly: AssemblyDescription("Bolinha que reage à voz do app do Claude")]
[assembly: AssemblyVersion("1.5.2.0")]
[assembly: AssemblyFileVersion("1.5.2.0")]

static class Programa
{
    [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr valor);

    // --escondida        abre só no ícone perto do relógio (é assim que ela abre junto com o Windows)
    // --guia             mostra o guia da primeira vez
    // --atualizada <nº>  abre depois de uma atualização, quando a versão antiga terminar de fechar
    // --demo             mostra a bolinha com uma fala simulada, sem precisar de conversa
    // --registro <arq>   anota só números (volume e estado) para conferir a reação
    [STAThread]
    static void Main(string[] args)
    {
        bool demo = false, escondida = false, guia = false; string registro = null;
        for (int i = 0; i < args.Length; i++)
        {
            if (args[i] == "--demo") demo = true;
            if (args[i] == "--escondida") escondida = true;
            if (args[i] == "--guia") guia = true;
            if (args[i] == "--atualizada" && i + 1 < args.Length) Atualizador.EsperarFechar(args[++i]);
            if (args[i] == "--registro" && i + 1 < args.Length) registro = args[++i];
        }
        bool nova;
        using (new Mutex(true, demo ? "Nix.Bolinha.demo" : "Nix.Bolinha", out nova))
        {
            var chamar = new EventWaitHandle(false, EventResetMode.AutoReset, demo ? "Nix.Bolinha.chamar.demo" : "Nix.Bolinha.chamar");
            if (!nova) { if (!escondida) chamar.Set(); return; }   // já está aberta: pede para ela aparecer
            if (!demo) Atualizador.Limpar();
            try { SetProcessDpiAwarenessContext(new IntPtr(-4)); } catch (EntryPointNotFoundException) { }
            Application.Run(new Janela(demo, registro) { Escondida = escondida, Chamar = chamar, ComGuia = guia });
        }
    }
}

// Liga e desliga a abertura junto com o Windows, só para o usuário atual e só quando a pessoa escolhe no menu.
// Aparece também no Gerenciador de Tarefas, em "Aplicativos de inicialização".
static class ComWindows
{
    const string Lugar = @"Software\Microsoft\Windows\CurrentVersion\Run";
    static string Comando { get { return "\"" + Application.ExecutablePath + "\" --escondida"; } }

    public static bool Ligado(string nome)
    {
        using (RegistryKey k = Registry.CurrentUser.OpenSubKey(Lugar))
            return k != null && string.Equals(k.GetValue(nome) as string, Comando, StringComparison.OrdinalIgnoreCase);
    }
    public static void Mudar(string nome, bool ligar)
    {
        using (RegistryKey k = Registry.CurrentUser.CreateSubKey(Lugar))
            if (ligar) k.SetValue(nome, Comando); else k.DeleteValue(nome, false);
    }
}

// ---------------------------------------------------------------- desenho

// As cores que a pessoa pode escolher. O laranja é o da imagem original; as outras repetem o mesmo degradê,
// do tom claro no alto ao escuro embaixo, trocando só os tons.
class Cor
{
    public string Nome; public Color Escuro, Meio, Claro, Brilho, Destaque;   // Destaque: botões acesos e detalhes do guia
    public Color Fio = Color.Empty;     // contorno fino, para o branco não sumir no fundo claro
    public Color Vidro = Color.Empty;   // luz macia de um lado só, como se ela brilhasse ali

    public static readonly Cor[] Todas =
    {
        new Cor { Nome = "Laranja", Escuro = Color.FromArgb(255, 60, 8), Claro = Color.FromArgb(255, 180, 28), Brilho = Color.FromArgb(255, 225, 120), Destaque = Color.FromArgb(255, 106, 5) },
        new Cor { Nome = "Verde", Escuro = Color.FromArgb(0, 132, 72), Meio = Color.FromArgb(18, 184, 84), Claro = Color.FromArgb(150, 236, 84), Brilho = Color.FromArgb(225, 255, 180), Destaque = Color.FromArgb(20, 176, 82) },
        new Cor { Nome = "Azul", Escuro = Color.FromArgb(18, 62, 236), Meio = Color.FromArgb(20, 124, 255), Claro = Color.FromArgb(70, 212, 255), Brilho = Color.FromArgb(200, 244, 255), Destaque = Color.FromArgb(38, 128, 255) },
        new Cor { Nome = "Vermelho", Escuro = Color.FromArgb(172, 0, 38), Meio = Color.FromArgb(230, 18, 46), Claro = Color.FromArgb(255, 112, 104), Brilho = Color.FromArgb(255, 208, 198), Destaque = Color.FromArgb(232, 34, 58) },
        new Cor { Nome = "Roxo", Escuro = Color.FromArgb(84, 22, 204), Meio = Color.FromArgb(136, 58, 246), Claro = Color.FromArgb(216, 146, 255), Brilho = Color.FromArgb(240, 214, 255), Destaque = Color.FromArgb(146, 80, 248) },
        new Cor { Nome = "Rosa", Escuro = Color.FromArgb(214, 22, 122), Meio = Color.FromArgb(250, 72, 162), Claro = Color.FromArgb(255, 176, 210), Brilho = Color.FromArgb(255, 228, 240), Destaque = Color.FromArgb(246, 78, 160) },
        new Cor { Nome = "Branco", Escuro = Color.FromArgb(200, 205, 217), Meio = Color.FromArgb(234, 237, 243), Claro = Color.FromArgb(255, 255, 255), Brilho = Color.FromArgb(255, 255, 255), Destaque = Color.FromArgb(234, 236, 242), Fio = Color.FromArgb(150, 155, 170) },
        new Cor { Nome = "Dark", Escuro = Color.FromArgb(14, 14, 18), Meio = Color.FromArgb(22, 22, 28), Claro = Color.FromArgb(92, 95, 110), Brilho = Color.FromArgb(150, 154, 172), Destaque = Color.FromArgb(112, 114, 128), Vidro = Color.FromArgb(124, 130, 154) },
        new Cor { Nome = "Dark Orange", Escuro = Color.FromArgb(8, 8, 11), Meio = Color.FromArgb(14, 14, 19), Claro = Color.FromArgb(88, 91, 106), Brilho = Color.FromArgb(150, 154, 172), Destaque = Color.FromArgb(255, 106, 5), Vidro = Color.FromArgb(255, 112, 20) },
        new Cor { Nome = "Dark Red", Escuro = Color.FromArgb(2, 2, 3), Meio = Color.FromArgb(5, 5, 7), Claro = Color.FromArgb(56, 52, 60), Brilho = Color.FromArgb(128, 118, 128), Destaque = Color.FromArgb(226, 30, 48), Vidro = Color.FromArgb(255, 34, 48) },
    };
    public static int Atual;
    public static Cor Escolhida { get { return Todas[Atual]; } }

    // Desenhos e letras por cima do Destaque: escuros quando ele é claro demais.
    double Luz { get { return .2126 * Math.Pow(Destaque.R / 255.0, 2.2) + .7152 * Math.Pow(Destaque.G / 255.0, 2.2) + .0722 * Math.Pow(Destaque.B / 255.0, 2.2); } }
    public Color Tinta { get { return Luz > .6 ? Color.FromArgb(34, 34, 38) : Color.White; } }
    public Color Letra { get { return Luz > .18 ? Color.FromArgb(26, 14, 6) : Color.White; } }

    // k: 0 no tom escuro, 1 no claro
    public float Tom(float k, Func<Color, byte> canal)
    {
        return (1 - k) * (1 - k) * canal(Escuro) + 2 * k * (1 - k) * canal(Meio) + k * k * canal(Claro);   // curva macia, sem faixa marcada no meio
    }
}

unsafe class Bola
{
    // Medidas do círculo dentro de nix.png
    const float CentroX = 626f, CentroY = 621f, RaioImagem = 392f;
    const int T = 160;            // lado da amostra de cores
    const float Alcance = 1.3f;   // a amostra vai de -1,3 a +1,3 raios

    static readonly float[] original = LerImagem();   // lida uma vez só e usada por todas as bolinhas
    readonly float[] cor = new float[T * T * 3];
    int pintada = -1;             // a cor que está em "cor"
    public int CorFixa = -1;      // o Menu mostra outra cor sem escolher; -1 usa a escolhida
    int Qual { get { return CorFixa >= 0 ? CorFixa : Cor.Atual; } }
    double faseCor, faseRespiro, volta;
    float agito;                  // o quanto o "líquido" está mexido; demora a assentar depois da fala
    readonly float[] gota = new float[Gotas * 3];
    const int Gotas = 4;

    public float RaioAtual;
    public bool Mexendo { get { return agito > .02f || Math.Abs(volta) > .02; } }

    static float[] LerImagem()
    {
        var original = new float[T * T * 3];
        using (Stream s = Assembly.GetExecutingAssembly().GetManifestResourceStream("nix.png"))
        using (var img = new Bitmap(s))
        using (var peq = new Bitmap(T, T, PixelFormat.Format32bppRgb))
        {
            using (Graphics g = Graphics.FromImage(peq))
            {
                g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                float r = RaioImagem * Alcance;
                g.DrawImage(img, new RectangleF(0, 0, T, T), new RectangleF(CentroX - r, CentroY - r, 2 * r, 2 * r), GraphicsUnit.Pixel);
            }
            BitmapData d = peq.LockBits(new Rectangle(0, 0, T, T), ImageLockMode.ReadOnly, PixelFormat.Format32bppRgb);
            byte* p = (byte*)d.Scan0;
            for (int y = 0; y < T; y++)
                for (int x = 0; x < T; x++)
                {
                    // Fora do círculo, repete a cor da borda: assim o preto nunca aparece.
                    float u = ((x + .5f) / T * 2 - 1) * Alcance, v = ((y + .5f) / T * 2 - 1) * Alcance;
                    float m = (float)Math.Sqrt(u * u + v * v);
                    if (m > .95f) { u *= .95f / m; v *= .95f / m; }
                    int sx = (int)((u / Alcance + 1) / 2 * T), sy = (int)((v / Alcance + 1) / 2 * T);
                    byte* q = p + sy * d.Stride + sx * 4;
                    int i = (y * T + x) * 3;
                    original[i] = q[0]; original[i + 1] = q[1]; original[i + 2] = q[2];
                }
            peq.UnlockBits(d);
        }
        return original;
    }

    void Pintar()
    {
        pintada = Qual;
        if (pintada == 0) { Array.Copy(original, cor, cor.Length); return; }
        Cor c = Cor.Todas[Qual];
        for (int i = 0; i < cor.Length; i += 3)
        {
            float k = Math.Max(0, Math.Min(1, (original[i + 1] - VerdeEscuro) / (VerdeClaro - VerdeEscuro)));   // no laranja, quem muda do escuro ao claro é o canal verde
            cor[i] = c.Tom(k, x => x.B); cor[i + 1] = c.Tom(k, x => x.G); cor[i + 2] = c.Tom(k, x => x.R);
        }
    }
    const float VerdeEscuro = 62, VerdeClaro = 180;

    // nivel: 0 (silêncio) a 1 (voz forte). Desenha em BGRA com a transparência já aplicada.
    // O contorno é sempre um círculo perfeito: a voz só aproxima e afasta (zoom). Por dentro, as cores giram e
    // gotas claras e escuras passeiam, como numa luminária de líquido. No silêncio, tudo volta ao degradê da imagem.
    public void Desenhar(uint* saida, int largura, int n, float raio, float nivel, float dt)
    {
        if (pintada != Qual) Pintar();
        faseRespiro += dt * 2 * Math.PI / 5.0;               // uma respiração a cada 5 s
        agito += (Math.Min(1, nivel * 1.25f) - agito) * (1 - (float)Math.Exp(-dt / (nivel * 1.25f > agito ? .18f : 1.0f)));
        faseCor += dt * (.5 + 1.6 * agito);
        volta += dt * 2.4 * agito;                           // gira enquanto fala...
        volta = Math.IEEERemainder(volta, 2 * Math.PI);
        volta *= Math.Exp(-dt * 1.1 * Math.Max(0, 1 - agito * 5));   // ...e volta à posição original pelo caminho mais curto

        float R = raio * (1 + .015f * (float)Math.Sin(faseRespiro) + .30f * nivel);
        RaioAtual = R;
        float giro = (float)(volta + .06 * Math.Sin(faseCor * 1.3)), centro = (n - 1) / 2f;
        float cg = (float)Math.Cos(giro), sg = (float)Math.Sin(giro);
        for (int i = 0; i < Gotas; i++)
        {
            double f = faseCor * (.8 + .17 * i) + i * 1.9;
            gota[i * 3] = .55f * (float)Math.Sin(f); gota[i * 3 + 1] = .60f * (float)Math.Cos(f * .83 + i);
            gota[i * 3 + 2] = (i % 2 == 0 ? -.62f : .55f) * agito;     // puxa para o amarelo ou para o vermelho
        }
        float luzR = Cor.Todas[Qual].Brilho.R, luzG = Cor.Todas[Qual].Brilho.G, luzB = Cor.Todas[Qual].Brilho.B;
        Color fio = Cor.Todas[Qual].Fio; bool temFio = !fio.IsEmpty; float grossura = Math.Max(1.2f, R * .022f);
        Color vidro = Cor.Todas[Qual].Vidro; bool temVidro = !vidro.IsEmpty; float dentro = Math.Max(3, R * (.3f + .16f * nivel));   // cresce com a voz
        float luz = .16f * nivel, escala = T / (2 * Alcance);

        fixed (float* c = cor, gs = gota)
            for (int y = 0; y < n; y++)
            {
                float py = y - centro, dy = py / R; uint* linha = saida + y * largura;
                for (int x = 0; x < n; x++)
                {
                    float px = x - centro;
                    float cobre = R - (float)Math.Sqrt(px * px + py * py) + .5f;   // borda suave
                    if (cobre <= 0) { linha[x] = 0; continue; }
                    float beira = temFio ? 1 - (cobre - 1) / grossura : 0;
                    float reflexo = temVidro ? 1 - (cobre - 1) / dentro : 0;
                    if (cobre > 1) cobre = 1;
                    float dx = px / R;
                    float puxa = 0;
                    if (agito > .004f)
                        for (float* g = gs, fim = gs + Gotas * 3; g < fim; g += 3)
                        {
                            float ex = dx - g[0], ey = dy - g[1], q = 1 - (ex * ex + ey * ey) * 1.25f;
                            if (q > 0) puxa += g[2] * q * q;
                        }
                    float u = dx * cg - dy * sg + puxa, v = dx * sg + dy * cg + puxa;
                    // Mantém a amostra dentro do círculo da imagem.
                    float m = u * u + v * v;
                    if (m > .9f) { m = .9487f / (float)Math.Sqrt(m); u *= m; v *= m; }
                    float fx = (u + Alcance) * escala - .5f, fy = (v + Alcance) * escala - .5f;
                    if (fx < 0) fx = 0; else if (fx > T - 1.001f) fx = T - 1.001f;
                    if (fy < 0) fy = 0; else if (fy > T - 1.001f) fy = T - 1.001f;
                    int ix = (int)fx, iy = (int)fy; fx -= ix; fy -= iy;
                    float* a = c + (iy * T + ix) * 3; float* b = a + T * 3;
                    float p00 = (1 - fx) * (1 - fy), p10 = fx * (1 - fy), p01 = (1 - fx) * fy, p11 = fx * fy;
                    float bl = a[0] * p00 + a[3] * p10 + b[0] * p01 + b[3] * p11;
                    float gr = a[1] * p00 + a[4] * p10 + b[1] * p01 + b[4] * p11;
                    float re = a[2] * p00 + a[5] * p10 + b[2] * p01 + b[5] * p11;
                    // Brilho: clareia com a voz, mais no alto à esquerda, onde a luz já está.
                    float l = luz * (1 - .5f * (dx + dy)); if (l < 0) l = 0;
                    re += (luzR - re) * l; gr += (luzG - gr) * l; bl += (luzB - bl) * l;
                    if (beira > 0) { if (beira > 1) beira = 1; beira *= .7f; re += (fio.R - re) * beira; gr += (fio.G - gr) * beira; bl += (fio.B - bl) * beira; }
                    if (reflexo > 0)
                    {
                        // A luz fica no lado oposto ao brilho e se apaga para dentro, sem virar contorno.
                        if (reflexo > 1) reflexo = 1;
                        float lado = (dx + dy) * .7071f; lado = lado > 0 ? lado * lado : 0;
                        reflexo *= reflexo * reflexo * (.11f + .79f * lado);
                        re += (vidro.R - re) * reflexo; gr += (vidro.G - gr) * reflexo; bl += (vidro.B - bl) * reflexo;
                    }
                    uint A = (uint)(cobre * 255 + .5f);
                    linha[x] = A << 24 | (uint)(re * cobre + .5f) << 16 | (uint)(gr * cobre + .5f) << 8 | (uint)(bl * cobre + .5f);
                }
            }
    }
}

// Transforma o volume em movimento macio: sobe rápido, desce devagar e nunca dá tranco.
class Suave
{
    float env, vel;
    public float Nivel;
    public void Passo(float pico, float dt)
    {
        float db = pico > 1e-6f ? 20 * (float)Math.Log10(pico) : -120;
        float alvo = Math.Max(0, Math.Min(1, (db + 42) / 42));
        env += (alvo - env) * (1 - (float)Math.Exp(-dt / (alvo > env ? .045f : .20f)));
        const float w = 17f;   // mola sem balanço
        for (int i = 0; i < 2; i++)
        {
            float h = dt / 2;
            vel += (w * w * (env - Nivel) - 2 * w * vel) * h;
            Nivel += vel * h;
        }
        Nivel = Math.Max(0, Math.Min(1.1f, Nivel));
    }
}

// ---------------------------------------------------------------- janela

// Janela sem moldura, transparente e sempre por cima, que não rouba o foco.
unsafe class Camada : Form
{
    IntPtr dc, bmp, antigo; Bitmap papel;
    protected uint* pontos; protected Graphics pincel; protected int larg, alt;

    public Camada()
    {
        Text = "Nix"; FormBorderStyle = FormBorderStyle.None; ShowInTaskbar = false; TopMost = true;
        StartPosition = FormStartPosition.Manual; AutoScaleMode = AutoScaleMode.None;
    }

    protected override bool ShowWithoutActivation { get { return true; } }
    protected override CreateParams CreateParams
    {
        get
        {
            CreateParams p = base.CreateParams;
            p.ExStyle |= 0x80000 | 0x8 | 0x80 | 0x8000000;   // transparente, por cima, fora do Alt+Tab, não rouba o foco
            return p;
        }
    }

    protected void CriarDesenho(int w, int h)
    {
        LiberarDesenho(); larg = w; alt = h;
        var bi = new BITMAPINFO { tam = 40, larg = larg, alt = -alt, planos = 1, bits = 32 };
        IntPtr mem;
        dc = CreateCompatibleDC(IntPtr.Zero);
        bmp = CreateDIBSection(dc, ref bi, 0, out mem, IntPtr.Zero, 0);
        antigo = SelectObject(dc, bmp); pontos = (uint*)mem;
        papel = new Bitmap(larg, alt, larg * 4, PixelFormat.Format32bppPArgb, mem);
        pincel = Graphics.FromImage(papel); pincel.SmoothingMode = SmoothingMode.AntiAlias;
    }

    protected void LiberarDesenho()
    {
        if (dc == IntPtr.Zero) return;
        pincel.Dispose(); papel.Dispose();
        SelectObject(dc, antigo); DeleteObject(bmp); DeleteDC(dc); dc = IntPtr.Zero;
    }

    protected void Publicar(Point canto, float opacidade)
    {
        var tam = new Size(larg, alt); var zero = new Point(0, 0);
        var mistura = new BLEND { op = 0, flags = 0, alfa = (byte)(255 * Math.Max(0, Math.Min(1, opacidade))), formato = 1 };
        UpdateLayeredWindow(Handle, IntPtr.Zero, ref canto, ref tam, dc, ref zero, 0, ref mistura, 2);
    }

    protected override void Dispose(bool tudo) { LiberarDesenho(); base.Dispose(tudo); }

    [StructLayout(LayoutKind.Sequential)]
    struct BITMAPINFO { public int tam, larg, alt; public short planos, bits; public int comp, tamImg, px, py, usadas, import, cores; }
    [StructLayout(LayoutKind.Sequential, Pack = 1)] struct BLEND { public byte op, flags, alfa, formato; }
    [DllImport("user32.dll")] protected static extern int GetDpiForWindow(IntPtr h);
    [DllImport("user32.dll")] protected static extern bool ShowWindow(IntPtr h, int modo);
    [DllImport("user32.dll")] protected static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] protected static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] protected static extern bool SetWindowPos(IntPtr h, IntPtr depois, int x, int y, int cx, int cy, uint f);
    [DllImport("user32.dll")] static extern bool UpdateLayeredWindow(IntPtr h, IntPtr tela, ref Point pos, ref Size tam, IntPtr orig, ref Point p, int chave, ref BLEND b, int f);
    [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr h);
    [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr h);
    [DllImport("gdi32.dll")] static extern IntPtr SelectObject(IntPtr h, IntPtr o);
    [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr o);
    [DllImport("gdi32.dll")] static extern IntPtr CreateDIBSection(IntPtr h, ref BITMAPINFO b, uint uso, out IntPtr mem, IntPtr s, uint d);
}

// A sombra fica numa janela própria, atrás da bolinha, para o clique em volta dela passar direto.
unsafe class Sombra : Camada
{
    const float Forca = .42f;
    float feita = -1;
    protected override CreateParams CreateParams { get { CreateParams p = base.CreateParams; p.ExStyle |= 0x20; return p; } }

    // R: raio da bolinha neste quadro. A sombra é um pouco maior, desfocada e deslocada para baixo.
    public void Por(Point centro, float R, float opacidade)
    {
        int n = 2 * (int)Math.Ceiling(R * 1.34f / 8 + 1) * 8;   // de 16 em 16, para não recriar a cada quadro
        if (n != larg) { CriarDesenho(n, n); feita = -1; }
        if (Math.Abs(R - feita) > .25f)
        {
            feita = R; float fora = R * 1.26f, borda = R * .46f, c = (n - 1) / 2f;
            for (int y = 0; y < n; y++)
                for (int x = 0; x < n; x++)
                {
                    float dx = x - c, dy = y - c, d2 = dx * dx + dy * dy;
                    if (d2 >= fora * fora) { pontos[y * n + x] = 0; continue; }
                    float s = Math.Min(1, (fora - (float)Math.Sqrt(d2)) / borda); s = s * s * (3 - 2 * s);
                    pontos[y * n + x] = (uint)(255 * Forca * s) << 24;
                }
        }
        Publicar(new Point(centro.X - n / 2, centro.Y - n / 2 + (int)(R * .11f)), opacidade);
    }
    public void Atras(IntPtr janela) { SetWindowPos(Handle, janela, 0, 0, 0, 0, 0x1 | 0x2 | 0x10 | 0x40); }
    public void Sumir() { ShowWindow(Handle, 0); }
}

// Uma gotinha do rastro que segue a bolinha na entrada.
unsafe class Gotinha : Camada
{
    bool naTela;
    public Gotinha(int lado) { CriarDesenho(lado, lado); Pintar(); }
    public void Pintar() { new Bola().Desenhar(pontos, larg, larg, larg / 2f - 1, 0, 0); }
    protected override CreateParams CreateParams { get { CreateParams p = base.CreateParams; p.ExStyle |= 0x20; return p; } }   // o clique passa por ela
    public void Por(PointF centro, float opacidade, IntPtr atrasDe)
    {
        Publicar(new Point((int)(centro.X - larg / 2f), (int)(centro.Y - alt / 2f)), opacidade);
        if (!naTela) { naTela = true; SetWindowPos(Handle, atrasDe, 0, 0, 0, 0, 0x1 | 0x2 | 0x10 | 0x40); }
    }
}

// A apresentação falada, com a voz em português que já vem no Windows. Sem internet e sem IA.
class Voz
{
    const double Passo = .015;
    readonly string fala; readonly bool natural;   // natural: a gravação que vem no programa; senão, a voz do Windows
    volatile bool pronta; byte[] wav; float[] picos;
    public bool Pronta { get { return pronta; } }
    public double Duracao { get; private set; }

    public Voz(string fala, bool natural) { this.fala = fala; this.natural = natural; }

    public void Preparar(bool tocar = false)
    {
        new Thread(() => { Gerar(); if (tocar && pronta) Tocar(); }) { IsBackground = true, Name = "voz" }.Start();
    }

    void Gerar()
    {
        try
        {
            if (natural)
                using (Stream g = typeof(Voz).Assembly.GetManifestResourceStream("voz.wav")) { wav = new byte[g.Length]; g.Read(wav, 0, wav.Length); }
            else using (var s = new SpeechSynthesizer())
            using (var m = new MemoryStream())
            {
                s.SelectVoiceByHints(VoiceGender.Female, VoiceAge.Adult, 0, new CultureInfo("pt-BR"));
                if (s.Voice.Culture.TwoLetterISOLanguageName != "pt") return;   // sem voz em português: só o texto na tela
                s.SetOutputToWaveStream(m);
                s.Speak(fala);
                s.SetOutputToNull();
                wav = m.ToArray();
            }
            int taxa = BitConverter.ToInt32(wav, 24), canais = BitConverter.ToInt16(wav, 22), p = 12;
            while (Encoding.ASCII.GetString(wav, p, 4) != "data") p += 8 + BitConverter.ToInt32(wav, p + 4);
            p += 8;
            int total = (wav.Length - p) / 2, bloco = (int)(taxa * canais * Passo);
            picos = new float[total / bloco + 1];
            for (int i = 0; i < total; i++) picos[i / bloco] = Math.Max(picos[i / bloco], Math.Abs(BitConverter.ToInt16(wav, p + i * 2) / 32768f));
            int fim = picos.Length - 1; while (fim > 0 && picos[fim] < .02f) fim--;   // a voz termina em silêncio: não esperar por ele
            Duracao = (fim + 1) * Passo;
            pronta = true;
        }
        catch (Exception) { }   // computador sem voz instalada ou sem som: a entrada acontece em silêncio
    }

    static System.Media.SoundPlayer tocando;
    public void Tocar()
    {
        // O Windows toca direto da memória: o som precisa ficar guardado e não mudar de lugar até acabar
        // (blocos com mais de 85 mil bytes o .NET não move).
        if (wav.Length < 100000) Array.Resize(ref wav, 100000);
        try { tocando = new System.Media.SoundPlayer(new MemoryStream(wav)); tocando.Play(); } catch (Exception) { }
    }
    public float PicoEm(double t) { int i = (int)(t / Passo); return i >= 0 && i < picos.Length ? picos[i] : 0; }
}

// A entrada: nasce pequenininha na borda, dá voltas pela tela toda, chega ao meio, se apresenta e voa para o lugar dela.
class Abertura
{
    readonly Rectangle tela; readonly Point casa; readonly float tamanhoFinal, tamanhoNoMeio; readonly Voz voz;
    readonly double varre; double inicio = -1, falaEm = -1, voaEm = -1; bool soa;
    const double Voo = 1.0;
    public PointF Onde; public float Tamanho = .1f, Pico; public bool Acabou, Apresentando;
    public bool Calada;   // só o texto, sem a voz
    public bool ComFala { get { return voz != null; } }

    public Abertura(Rectangle tela, Point casa, float tamanhoFinal, Voz voz)
    {
        this.tela = tela; this.casa = casa; this.tamanhoFinal = tamanhoFinal; this.voz = voz;
        tamanhoNoMeio = Math.Max(1.5f, tamanhoFinal); varre = voz != null ? 3.0 : 2.0;
    }

    static double Macio(double k) { k = Math.Max(0, Math.Min(1, k)); return k * k * k * (k * (k * 6 - 15) + 10); }

    public void Passo(double agora)
    {
        if (inicio < 0) inicio = agora;
        double t = agora - inicio, cx = tela.Left + tela.Width / 2.0, cy = tela.Top + tela.Height / 2.0;
        Pico = 0;
        if (t < varre)
        {
            // Espiral: começa na borda e vai fechando até o centro.
            double k = t / varre, e = .35 * k + .65 * Macio(k), raio = Math.Pow(1 - e, .75), a = 2.7 + e * 2 * Math.PI * 1.9;
            Onde = new PointF((float)(cx + Math.Cos(a) * tela.Width * .45 * raio), (float)(cy + Math.Sin(a) * tela.Height * .41 * raio));
            Tamanho = (float)(.10 + .50 * e);
            return;
        }
        double p = t - varre;
        if (voaEm < 0)
        {
            Onde = new PointF((float)cx, (float)cy);
            // Cresce passando um pouquinho do ponto e assenta.
            double q = Math.Min(1, p / .65) - 1;
            Tamanho = (float)(.60 + (tamanhoNoMeio - .60) * (1 + 2.2 * q * q * q + 1.2 * q * q));
            if (voz == null) { if (p > .8) voaEm = t; return; }
            if (falaEm < 0 && p > .5 && (voz.Pronta || p > 2)) { falaEm = t; soa = voz.Pronta && !Calada; if (soa) voz.Tocar(); }
            if (falaEm < 0) return;
            double f = t - falaEm, dura = soa ? voz.Duracao : 1.8;
            Apresentando = f < dura + .2;
            if (voz.Pronta && f < dura) Pico = voz.PicoEm(f - .06);
            if (f > dura + .5) voaEm = t;
            return;
        }
        // Voo em curva até o canto escolhido.
        double v = Macio((t - voaEm) / Voo), mx = (cx + casa.X) / 2, my = (cy + casa.Y) / 2 - tela.Height * .22;
        Onde = new PointF((float)((1 - v) * (1 - v) * cx + 2 * v * (1 - v) * mx + v * v * casa.X), (float)((1 - v) * (1 - v) * cy + 2 * v * (1 - v) * my + v * v * casa.Y));
        Tamanho = (float)(tamanhoNoMeio + (tamanhoFinal - tamanhoNoMeio) * v);
        Acabou = t - voaEm >= Voo;
    }
}

enum Botao { Nenhum = -1, Cadeado, Menor, Maior, Mover, Minimizar }

// Os desenhos dos botões, usados pela bolinha e pelo guia.
static class Icones
{
    public static void Desenhar(Graphics g, Botao b, bool trancada, Pen l)
    {
        if (b == Botao.Menor || b == Botao.Maior)
        {
            g.DrawLine(l, -5.5f, 0, 5.5f, 0);
            if (b == Botao.Maior) g.DrawLine(l, 0, -5.5f, 0, 5.5f);
        }
        else if (b == Botao.Cadeado)
        {
            using (var cheio = new SolidBrush(l.Color))
            using (GraphicsPath corpo = Arredondado(new RectangleF(-6, -1, 12, 8.5f), 2)) g.FillPath(cheio, corpo);
            float x = trancada ? -3.8f : 1.2f;   // aberto: a argola fica para o lado
            g.DrawArc(l, x, -7.5f, 7.6f, 7.6f, 180, 180);
            g.DrawLine(l, x, -3.7f, x, -1);
            if (trancada) g.DrawLine(l, x + 7.6f, -3.7f, x + 7.6f, -1);
        }
        else if (b == Botao.Minimizar)
        {
            g.DrawLine(l, 0, -6.5f, 0, 2); g.DrawLines(l, new[] { new PointF(-3.8f, -1.6f), new PointF(0, 2.2f), new PointF(3.8f, -1.6f) });
            g.DrawLine(l, -5.5f, 6, 5.5f, 6);
        }
        else
        {
            g.DrawLine(l, -7, 0, 7, 0); g.DrawLine(l, 0, -7, 0, 7);
            for (int i = 0; i < 4; i++) { g.DrawLines(l, new[] { new PointF(-2.4f, -4.8f), new PointF(0, -7.2f), new PointF(2.4f, -4.8f) }); g.RotateTransform(90); }
        }
    }

    public static GraphicsPath Arredondado(RectangleF r, float raio)
    {
        var g = new GraphicsPath(); float d = raio * 2;
        g.AddArc(r.X, r.Y, d, d, 180, 90); g.AddArc(r.Right - d, r.Y, d, d, 270, 90);
        g.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90); g.AddArc(r.X, r.Bottom - d, d, d, 90, 90);
        g.CloseFigure(); return g;
    }
}

// Em algumas versões do Windows 11 (vista na 26300), o menu abre em branco e cada opção só aparece quando o mouse passa por ela.
// Enquanto houver menu aberto, manda desenhar cada um (e as listas de dentro) sem parar nos primeiros instantes: assim ele já surge com as letras.
static class MenuVisivel
{
    static readonly System.Windows.Forms.Timer relogio = new System.Windows.Forms.Timer { Interval = 15 };
    static readonly Stopwatch tempo = Stopwatch.StartNew();
    static readonly Dictionary<IntPtr, long> menus = new Dictionary<IntPtr, long>();   // desde quando cada um está aberto
    static long ultimo;

    static MenuVisivel() { relogio.Tick += delegate { Passo(); }; }
    public static void Vigiar() { ultimo = tempo.ElapsedMilliseconds; relogio.Start(); }

    static void Passo()
    {
        long agora = tempo.ElapsedMilliseconds; var abertos = new List<IntPtr>(); var nome = new StringBuilder(16);
        EnumThreadWindows(GetCurrentThreadId(), (h, l) => { if (IsWindowVisible(h) && GetClassName(h, nome, 16) > 0 && nome.ToString() == "#32768") abertos.Add(h); return true; }, IntPtr.Zero);
        foreach (IntPtr h in new List<IntPtr>(menus.Keys)) if (!abertos.Contains(h)) menus.Remove(h);
        foreach (IntPtr h in abertos)
        {
            if (!menus.ContainsKey(h)) menus[h] = agora;
            if (agora - menus[h] < 600) RedrawWindow(h, IntPtr.Zero, IntPtr.Zero, 0x585);
        }
        if (abertos.Count > 0) ultimo = agora; else if (agora - ultimo > 1000) relogio.Stop();
    }

    delegate bool Janelas(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumThreadWindows(int linha, Janelas f, IntPtr l);
    [DllImport("kernel32.dll")] static extern int GetCurrentThreadId();
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern bool RedrawWindow(IntPtr h, IntPtr area, IntPtr regiao, int como);
}

unsafe class Janela : Camada
{
    const float RaioBase = 75;               // bolinha de 150 pontos de largura no tamanho normal
    const float Folga = 110f / 75f;          // espaço em volta para ela crescer com a voz
    const float Cresce = 101f / 75f;          // até onde ela chega com voz forte
    const float TamanhoPadrao = .75f;        // na primeira vez: no alto da tela, bem no centro (escolha do usuário)
    const float AlturaPadrao = 133;
    const float MenorTamanho = .4f, MaiorTamanho = 2f;
    const int LadoBotao = 30;

    readonly bool demo;
    public bool Escondida, ComGuia; public EventWaitHandle Chamar;
    Guia guia; Painel painel;
    readonly Bola bola = new Bola();
    readonly Sombra sombra = new Sombra();
    readonly Suave suave = new Suave();
    readonly OuvinteDoClaude ouvinte = new OuvinteDoClaude();
    readonly System.Windows.Forms.Timer relogio = new System.Windows.Forms.Timer();
    readonly Stopwatch tempo = Stopwatch.StartNew();
    readonly NotifyIcon icone = new NotifyIcon();
    readonly string arquivoAjustes = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "ajustes.txt");
    readonly StreamWriter registro;

    // Ajustes guardados: o centro da bolinha na tela, o tamanho e o cadeado
    Point centro, casa; float tamanho = TamanhoPadrao, tamanhoAlvo = TamanhoPadrao; bool trancada, comVoz, vozNatural = true;   // vem muda: pelas caixas de som, o microfone ouve a apresentação

    int lado; float dpi = 1;                 // lado do quadrado da bolinha
    double ultimo, mostrarAte = -1, proximoRegistro, proximaFrente, mouseVistoEm = -100, descansarEm = double.MaxValue;
    bool? pedido;                            // o que a pessoa escolheu no menu, até a conversa mudar
    bool conversaAntes, naTela, arrastando, menuAberto;
    float presenca, barra;                   // 0 = sumida, 1 = inteira
    float tranca;                            // 0 = menu aberto, 1 = só o cadeado no meio
    Point pega; Botao sobre = Botao.Nenhum;

    // A apresentação pode ser trocada em apresentacao.txt: na 1ª linha, a frase que aparece na tela;
    // na 2ª (se precisar), a mesma frase escrita do jeito que se fala, para a voz pronunciar certo.
    // A voz gravada só diz "Oi, eu sou a Nix": com outra frase, quem fala é a voz do Windows.
    const string FrasePadrao = "Oi, eu sou a Nix";
    string frase = FrasePadrao, fala = "Oi! Eu sou a Nics.";
    Abertura abertura; float legenda, larguraDaFrase;
    readonly List<Gotinha> rastro = new List<Gotinha>();
    readonly List<KeyValuePair<double, PointF>> caminho = new List<KeyValuePair<double, PointF>>();

    public Janela(bool demo, string arqRegistro)
    {
        this.demo = demo;
        if (arqRegistro != null) registro = new StreamWriter(arqRegistro, false, Encoding.UTF8) { AutoFlush = true };

        var menu = new ContextMenu();
        var alternar = new MenuItem("Minimizar", delegate { Alternar(); });
        var trancar = new MenuItem("Trancar", delegate { Trancar(); });
        menu.MenuItems.Add(alternar);
        menu.MenuItems.Add(trancar);
        menu.MenuItems.Add(new MenuItem("Menu", delegate { AbrirPainel(); }));
        menu.MenuItems.Add("-");
        menu.MenuItems.Add(new MenuItem("Fechar a Nix", delegate { Close(); }));
        menu.Popup += delegate
        {
            alternar.Text = Visivel() ? "Minimizar" : "Mostrar agora";
            trancar.Text = trancada ? "Destrancar" : "Trancar";
            MenuVisivel.Vigiar();
        };
        ContextMenu = menu;
        icone.Text = demo ? "Nix (demonstração)" : "Nix"; icone.ContextMenu = menu;
        icone.MouseClick += delegate(object o, MouseEventArgs e) { if (e.Button == MouseButtons.Left) Alternar(); };
        relogio.Tick += delegate { Quadro(); };
    }

    protected override void OnLoad(EventArgs e)
    {
        base.OnLoad(e);
        dpi = Math.Max(.5f, GetDpiForWindow(Handle) / 96f);
        centro = LugarPadrao();
        Ler(); LerApresentacao();
        Medir(); centro = casa = DentroDaTela(centro);
        icone.Icon = CriarIcone(); icone.Visible = true;
        if (!demo) ouvinte.Iniciar();
        if (Escondida) Descansar();
        else if (!demo && (ComGuia || !File.Exists(arquivoAjustes))) AbrirGuia(true);   // primeira vez
        else if (ComAbertura) Abrir(true); else mostrarAte = 8;
        relogio.Interval = 15; relogio.Start();
    }

    // ---- entrada

    // Na primeira vez, o guia vem antes; quando ele fecha, a bolinha faz a entrada.
    void AbrirGuia(bool comEntrada)
    {
        if (guia != null) { guia.Activate(); return; }
        EncerrarAbertura(tempo.Elapsed.TotalSeconds);
        comWindowsLigado = ComWindows.Ligado("Nix");
        guia = new Guia(frase, MudarCor, OpcaoFalar(), OpcaoNatural(), OpcaoComWindows()) { Icon = icone.Icon };
        guia.FormClosed += delegate
        {
            guia = null; Guardar(); relogio.Interval = 15; descansarEm = tempo.Elapsed.TotalSeconds + 5;
            if (comEntrada && !IsDisposed) Abrir(true);
        };
        guia.Show(); guia.Activate();
    }

    Opcao OpcaoFalar() { return new Opcao { Nome = "Falar na apresentação", Ligada = () => comVoz, Trocar = () => { comVoz = !comVoz; Guardar(); } }; }
    Opcao OpcaoNatural() { return frase == FrasePadrao ? new Opcao { Nome = "Voz natural", Ligada = () => vozNatural, Trocar = TrocarVoz } : null; }
    Opcao OpcaoComWindows() { return new Opcao { Nome = "Abrir junto com o Windows", Ligada = () => comWindowsLigado, Trocar = TrocarComWindows }; }

    // ---- Menu

    static Linha ComChave(Opcao o, string nota) { return o == null ? null : new Linha { Nome = o.Nome, Nota = nota, Chave = o }; }

    void AbrirPainel()
    {
        if (guia != null) { guia.Activate(); return; }
        if (painel != null) { painel.Activate(); return; }
        comWindowsLigado = ComWindows.Ligado("Nix"); recado = null;
        double voltou = double.MinValue;
        var padrao = new Linha { Nome = "Voltar ao lugar e tamanho padrão", Fazer = () => { VoltarAoPadrao(); voltou = tempo.Elapsed.TotalSeconds; }, Estado = () => tempo.Elapsed.TotalSeconds - voltou < 2.5 ? "Pronto" : null };
        int r = (int)(RaioBase * Cresce * tamanho * dpi);
        painel = new Painel(MudarCor, Screen.FromPoint(centro).WorkingArea, Visivel() ? new Rectangle(centro.X - r, centro.Y - r, 2 * r, 2 * r) : Rectangle.Empty,
            demo ? new Linha[0] : new[] { ComChave(OpcaoFalar(), "Pode dar retorno na caixa de som"), ComChave(OpcaoNatural(), null), ComChave(OpcaoComWindows(), null) },
            demo ? new[] { padrao } : new[] { padrao,
                new Linha { Nome = "Como usar a Nix", Fazer = () => { painel.Close(); AbrirGuia(false); } },
                new Linha { Nome = "Verificar atualizações", Fazer = VerificarAtualizacao, Estado = () => recado ?? "Versão " + Atualizador.Atual } }) { Icon = icone.Icon };
        painel.FormClosed += delegate { painel = null; Guardar(); descansarEm = tempo.Elapsed.TotalSeconds + 5; };
        painel.Show(); painel.Activate();
    }

    void VoltarAoPadrao() { EncerrarAbertura(tempo.Elapsed.TotalSeconds); centro = casa = LugarPadrao(); tamanhoAlvo = TamanhoPadrao; Guardar(); }

    void MudarCor(int qual)
    {
        Cor.Atual = qual; Guardar();   // a bolinha e o guia se pintam sozinhos no próximo quadro
        foreach (Gotinha g in rastro) g.Pintar();
        Icon antigo = icone.Icon; icone.Icon = CriarIcone();
        if (guia != null) guia.Icon = icone.Icon;
        if (painel != null) painel.Icon = icone.Icon;
        if (antigo != null) DestroyIcon(antigo.Handle);
    }
    [DllImport("user32.dll")] static extern bool DestroyIcon(IntPtr icone);

    bool UsaNatural { get { return vozNatural && frase == FrasePadrao; } }
    void TrocarVoz()
    {
        vozNatural = !vozNatural; Guardar();
        new Voz(fala, UsaNatural).Preparar(true);   // toca uma vez, para a pessoa ouvir o que escolheu
    }

    bool comWindowsLigado = ComWindows.Ligado("Nix");
    void TrocarComWindows()
    {
        try { ComWindows.Mudar("Nix", !ComWindows.Ligado("Nix")); }
        catch (Exception) { MessageBox.Show("O Windows não deixou mudar essa opção.", "Nix"); }
        comWindowsLigado = ComWindows.Ligado("Nix");
    }

    // ---- atualização

    bool atualizando; string recado;   // o recado aparece na linha "Verificar atualizações" do Menu
    void VerificarAtualizacao()
    {
        if (atualizando) return;
        Ocupada("Procurando...");
        EmSegundoPlano(Atualizador.Procurar, v =>
        {
            Ocupada(null);
            if (v.Numero <= Atualizador.Atual) { recado = "Você já tem a mais nova"; if (painel == null) Avisar("Você já está com a versão mais nova da Nix (" + Atualizador.Atual + ")."); return; }
            if (!Perguntar("Saiu a versão " + v.Numero + " da Nix. A sua é a " + Atualizador.Atual + ".\n\nAtualizar agora? Ela fecha e abre de novo sozinha, com as suas escolhas guardadas.")) return;
            Ocupada("Atualizando...");
            EmSegundoPlano(() => { Atualizador.Trocar(v); return v; }, pronta => { Guardar(); Atualizador.AbrirNova(); Close(); });
        });
    }
    void Ocupada(string texto) { atualizando = texto != null; recado = texto; }

    void EmSegundoPlano(Func<VersaoNova> trabalho, Action<VersaoNova> depois)
    {
        new Thread(() =>
        {
            VersaoNova v = null; Exception erro = null;
            try { v = trabalho(); } catch (Exception e) { erro = e; }
            try
            {
                BeginInvoke((Action)delegate
                {
                    if (erro == null) { depois(v); return; }
                    Ocupada(null);
                    if (Perguntar("Não consegui atualizar. A sua Nix continua como estava.\n\n" + erro.Message + "\n\nAbrir a página para baixar à mão?")) Process.Start(Atualizador.Versoes + "/latest");
                });
            }
            catch (InvalidOperationException) { }   // a Nix foi fechada no meio
        }) { IsBackground = true, Name = "atualizar" }.Start();
    }
    protected virtual void Avisar(string s) { using (var f = new Form { TopMost = true }) MessageBox.Show(f, s, "Nix", MessageBoxButtons.OK, MessageBoxIcon.Information); }
    protected virtual bool Perguntar(string s) { using (var f = new Form { TopMost = true }) return MessageBox.Show(f, s, "Nix", MessageBoxButtons.YesNo, MessageBoxIcon.Question) == DialogResult.Yes; }

    protected virtual bool ComAbertura { get { return true; } }

    // Ao se esconder, devolve ao Windows a memória que só servia para desenhar e falar.
    static void Descansar()
    {
        GC.Collect(); GC.WaitForPendingFinalizers(); GC.Collect();
        using (Process p = Process.GetCurrentProcess()) SetProcessWorkingSetSize(p.Handle, new IntPtr(-1), new IntPtr(-1));
    }
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("kernel32.dll")] static extern bool SetProcessWorkingSetSize(IntPtr p, IntPtr min, IntPtr max);

    // Ao abrir o programa e em cada chamada nova. Sem "Falar na apresentação" ligado, aparece só o texto.
    void Abrir(bool falando)
    {
        if (abertura != null) return;
        Voz voz = null;
        if (falando) { voz = new Voz(fala, UsaNatural); voz.Preparar(); }
        using (var fonte = new Font("Segoe UI", 20 * dpi, FontStyle.Bold, GraphicsUnit.Pixel))
            larguraDaFrase = pincel.MeasureString(frase, fonte).Width + 22 * dpi;
        abertura = new Abertura(Screen.FromPoint(centro).Bounds, centro, tamanhoAlvo, voz);
        for (int i = 0; i < 9; i++) rastro.Add(new Gotinha((int)((44 - i * 3.6f) * dpi)));
    }

    void EncerrarAbertura(double agora)
    {
        if (abertura == null) return;
        centro = casa; tamanho = tamanhoAlvo;
        if (abertura.ComFala) mostrarAte = agora + 8;   // fora de conversa, ainda fica uns segundos na tela
        abertura = null; legenda = 0; Medir(); descansarEm = agora + 4;
        foreach (Gotinha g in rastro) g.Dispose();
        rastro.Clear(); caminho.Clear();
    }

    // Cada gotinha repete o caminho da bolinha com um pequeno atraso; quando ela para, as gotas se juntam a ela.
    void MoverRastro(double agora)
    {
        caminho.Add(new KeyValuePair<double, PointF>(agora, abertura.Onde));
        while (caminho.Count > 2 && caminho[1].Key < agora - .8) caminho.RemoveAt(0);
        int c = caminho.Count - 1;
        for (int i = 0; i < rastro.Count; i++)
        {
            double quando = agora - .034 * (i + 1);
            while (c > 0 && caminho[c].Key > quando) c--;
            PointF p = caminho[c].Value;
            if (c + 1 < caminho.Count && caminho[c].Key <= quando)
            {
                float f = (float)((quando - caminho[c].Key) / Math.Max(1e-4, caminho[c + 1].Key - caminho[c].Key)); PointF q = caminho[c + 1].Value;
                p = new PointF(p.X + (q.X - p.X) * f, p.Y + (q.Y - p.Y) * f);
            }
            float dx = p.X - abertura.Onde.X, dy = p.Y - abertura.Onde.Y, longe = (float)Math.Sqrt(dx * dx + dy * dy);
            rastro[i].Por(p, presenca * Math.Min(1, longe / (Raio + 12 * dpi)) * .32f * (1 - i / (float)rastro.Count), Handle);
        }
    }

    void DesenharLegenda()
    {
        using (var fonte = new Font("Segoe UI", 20 * dpi, FontStyle.Bold, GraphicsUnit.Pixel))
        using (var fundo = new SolidBrush(Color.FromArgb((int)(220 * legenda), 24, 22, 22)))
        using (var tinta = new SolidBrush(Color.FromArgb((int)(255 * legenda), 255, 255, 255)))
        using (var meio = new StringFormat { Alignment = StringAlignment.Center, LineAlignment = StringAlignment.Center })
        {
            float w = larguraDaFrase;
            var b = new RectangleF((larg - w) / 2, Barra(0).Top, w, LadoB + 2 * dpi);
            using (GraphicsPath f = Icones.Arredondado(b, b.Height / 2)) pincel.FillPath(fundo, f);
            pincel.TextRenderingHint = System.Drawing.Text.TextRenderingHint.AntiAlias;
            pincel.DrawString(frase, fonte, tinta, b, meio);
        }
        pincel.Flush();
    }

    // ---- ajustes

    Point LugarPadrao()
    {
        Rectangle t = Screen.PrimaryScreen.Bounds;
        return new Point(t.Left + t.Width / 2, t.Top + (int)(AlturaPadrao * dpi));
    }

    void Ler()
    {
        try
        {
            string[] v = File.ReadAllText(arquivoAjustes).Split(';');
            var c = new Point(int.Parse(v[0]), int.Parse(v[1]));
            float t = float.Parse(v[2], CultureInfo.InvariantCulture);
            trancada = v[3].Trim() == "1"; tranca = trancada ? 1 : 0; centro = c; 
            // Até a 1.2 eram cinco campos e a voz vinha ligada sem a pessoa escolher: esses ajustes também começam mudos.
            comVoz = v.Length > 5 && v[4].Trim() == "1"; vozNatural = v.Length < 6 || v[5].Trim() != "0";
            int qual; if (v.Length > 6 && int.TryParse(v[6], out qual) && qual >= 0 && qual < Cor.Todas.Length) Cor.Atual = qual;
            tamanho = tamanhoAlvo = Math.Max(MenorTamanho, Math.Min(MaiorTamanho, t));
        }
        catch (Exception) { }   // primeira vez ou arquivo estragado: fica no lugar e no tamanho padrão
    }

    void LerApresentacao()
    {
        try
        {
            string[] l = File.ReadAllLines(Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "apresentacao.txt"), Encoding.UTF8);
            if (l.Length == 0 || l[0].Trim() == "") return;
            frase = Curta(l[0]); fala = l.Length > 1 && l[1].Trim() != "" ? Curta(l[1]) : frase;
        }
        catch (IOException) { } catch (UnauthorizedAccessException) { }   // sem o arquivo, vale a apresentação da Nix
    }
    static string Curta(string s) { s = s.Trim(); return s.Length > 80 ? s.Substring(0, 80) : s; }

    void Guardar()
    {
        try { File.WriteAllText(arquivoAjustes, string.Format(CultureInfo.InvariantCulture, "{0};{1};{2:0.000};{3};{4};{5};{6}", casa.X, casa.Y, tamanhoAlvo, trancada ? 1 : 0, comVoz ? 1 : 0, vozNatural ? 1 : 0, Cor.Atual)); }
        catch (IOException) { } catch (UnauthorizedAccessException) { }
    }

    void MudarTamanho(float vezes)
    {
        if (trancada || abertura != null) return;
        tamanhoAlvo = Math.Max(MenorTamanho, Math.Min(MaiorTamanho, tamanhoAlvo * vezes));
        Guardar();
    }

    // ---- medidas

    float Raio { get { return RaioBase * tamanho * dpi; } }
    float LadoB { get { return LadoBotao * dpi; } }
    const int Botoes = 5;

    // Retângulo dos botões, em coordenadas da janela. Ao trancar, ele encolhe até sobrar só o cadeado no meio.
    RectangleF Barra(float fechada)
    {
        float w = (Botoes - (Botoes - 1) * fechada) * LadoB + 8 * dpi, y = lado / 2f + Raio * Cresce + 3 * dpi;
        return new RectangleF((larg - w) / 2, y, w, LadoB + 4 * dpi);
    }

    void Medir()
    {
        lado = 2 * (int)Math.Ceiling(Raio * Folga);
        CriarDesenho(Math.Max(Math.Max(lado, abertura != null ? 2 * (int)(larguraDaFrase / 2 + 1) : 0), 2 * (int)Math.Ceiling((5 * LadoB + 12 * dpi) / 2)),
                     Math.Max(lado, (int)Math.Ceiling(lado / 2f + Raio * Cresce + LadoB + 9 * dpi)));
    }

    // A bolinha e os botões ficam sempre inteiros dentro da tela.
    Point DentroDaTela(Point c)
    {
        Rectangle t = Screen.FromPoint(c).Bounds;
        int r = (int)Math.Ceiling(Math.Max(Raio, (5 * LadoB + 12 * dpi) / 2)), cima = (int)Raio, baixo = alt - lado / 2;
        return new Point(Math.Max(t.Left + r, Math.Min(t.Right - r, c.X)), Math.Max(t.Top + cima, Math.Min(t.Bottom - baixo, c.Y)));
    }

    Point CantoDaJanela { get { return new Point(centro.X - larg / 2, centro.Y - lado / 2); } }

    Icon CriarIcone()
    {
        const int n = 32;
        using (var b = new Bitmap(n, n, PixelFormat.Format32bppPArgb))
        {
            BitmapData d = b.LockBits(new Rectangle(0, 0, n, n), ImageLockMode.WriteOnly, PixelFormat.Format32bppPArgb);
            new Bola().Desenhar((uint*)d.Scan0, n, n, 14.5f, 0, 0);
            b.UnlockBits(d);
            return Icon.FromHandle(b.GetHicon());
        }
    }

    // Minimizada, fica só o ícone perto do relógio. Ela volta com um clique nele ou na próxima conversa.
    void Alternar() { EncerrarAbertura(tempo.Elapsed.TotalSeconds); pedido = !Visivel(); mostrarAte = 0; relogio.Interval = 15; }

    bool Visivel()
    {
        if (guia != null) return false;   // a bolinha está no guia
        if (pedido.HasValue) return pedido.Value;
        return abertura != null || demo || ouvinte.Conversando || tempo.Elapsed.TotalSeconds < mostrarAte;
    }

    // Fala de mentira, para ver o movimento sem conversa: sílabas, frases e pausas.
    public static float FalaSimulada(double t)
    {
        double ciclo = t % 9; if (ciclo > 5.5) return 0;
        double silaba = Math.Pow(Math.Abs(Math.Sin(t * 9.1 + Math.Sin(t * 2.3))), 1.5);
        double frase = .45 + .55 * Math.Abs(Math.Sin(t * 1.7) * Math.Sin(t * .9 + 1));
        return (float)(.45 * silaba * frase);
    }

    // ---- um quadro da animação

    void Quadro()
    {
        double agora = tempo.Elapsed.TotalSeconds;
        float dt = (float)Math.Min(.1, agora - ultimo); ultimo = agora;

        if (agora > descansarEm && abertura == null && suave.Nivel < .01f) { descansarEm = double.MaxValue; Descansar(); }   // solta a memória da voz

        bool conversa = ouvinte.Conversando;
        if (conversa != conversaAntes)
        {
            pedido = null; conversaAntes = conversa;
            if (conversa && ouvinte.ChamadaNova() && ComAbertura && guia == null) Abrir(true);
        }
        // Dois cliques no Nix.exe com ela já aberta: aparece e se apresenta de novo.
        if (Chamar != null && Chamar.WaitOne(0) && abertura == null) { pedido = null; if (guia != null) guia.Activate(); else Abrir(true); }
        if (abertura != null)
        {
            abertura.Calada = !comVoz;
            abertura.Passo(agora);
            if (abertura.Acabou) EncerrarAbertura(agora);
            else { centro = Point.Round(abertura.Onde); tamanho = abertura.Tamanho; }
        }

        float pico = abertura != null ? abertura.Pico : demo ? FalaSimulada(agora) : ouvinte.Pico;
        suave.Passo(pico, dt);

        bool querer = Visivel();
        presenca += ((querer ? 1 : 0) - presenca) * (1 - (float)Math.Exp(-dt / .14f));
        if (!querer && presenca < .01f) presenca = 0;

        if (registro != null && agora >= proximoRegistro)
        {
            proximoRegistro = agora + .1;
            registro.WriteLine(string.Format(CultureInfo.InvariantCulture, "{0:HH:mm:ss.f} conversa={1} pico={2:0.0000} movimento={3:0.000} naTela={4}",
                DateTime.Now, conversa ? 1 : 0, pico, suave.Nivel, naTela ? 1 : 0));
        }

        if (presenca <= 0)
        {
            if (naTela) { ShowWindow(Handle, 0); sombra.Sumir(); naTela = false; ouvinte.Atenta = false; Descansar(); }
            // Ao abrir, o .NET mostra a janela antes do primeiro desenho: vazia, ela não aparece, mas segura os cliques no canto da tela.
            else if (IsWindowVisible(Handle)) ShowWindow(Handle, 0);
            relogio.Interval = 400;   // sumida: quase não trabalha
            return;
        }

        bool mudando = abertura != null || Math.Abs(tamanhoAlvo - tamanho) > .002f;
        if (abertura != null) { }
        else if (mudando) tamanho += (tamanhoAlvo - tamanho) * (1 - (float)Math.Exp(-dt / .07f));
        else if (tamanho != tamanhoAlvo) tamanho = tamanhoAlvo;
        int novoLado = 2 * (int)Math.Ceiling(Raio * Folga);
        if (novoLado != lado) { Medir(); if (!arrastando && abertura == null) centro = casa = DentroDaTela(centro); }

        VerMouse(agora);
        bool querBarra = abertura == null && (arrastando || agora - mouseVistoEm < .5);
        barra += ((querBarra ? 1 : 0) - barra) * (1 - (float)Math.Exp(-dt / .08f));
        if (!querBarra && barra < .02f) barra = 0;
        float alvoTranca = trancada ? 1 : 0;
        tranca += (alvoTranca - tranca) * (1 - (float)Math.Exp(-dt / .11f));
        if (Math.Abs(alvoTranca - tranca) < .004f) tranca = alvoTranca;

        // Falando ou sendo mexida: cerca de 60 quadros por segundo. Só respirando: metade.
        bool agitada = suave.Nivel > .01f || pico > .005f || bola.Mexendo || presenca < .98f || mudando || arrastando || (barra > 0 && (barra < .98f || (tranca > 0 && tranca < 1)));
        int passo = agitada ? 15 : 30;
        if (relogio.Interval != passo) relogio.Interval = passo;

        for (uint* p = pontos, fim = pontos + larg * alt; p < fim; p++) *p = 0;
        bola.Desenhar(pontos + (larg - lado) / 2, larg, lado, Raio * (.75f + .25f * presenca), suave.Nivel, dt);
        if (barra > 0) DesenharBotoes();
        if (abertura != null)
        {
            legenda += ((abertura.Apresentando ? 1 : 0) - legenda) * (1 - (float)Math.Exp(-dt / .12f));
            if (legenda > .01f) DesenharLegenda();
        }

        sombra.Por(centro, bola.RaioAtual, presenca);
        Publicar(CantoDaJanela, presenca + .02f);
        // De tempos em tempos volta para a frente, para nenhuma outra janela "sempre por cima" cobri-la.
        if (!naTela || (agora >= proximaFrente && !menuAberto))
        {
            proximaFrente = agora + 1;
            // ShowWindow avisa o .NET que a janela voltou; só com SetWindowPos ele a trata como invisível e o menu dá erro.
            if (!naTela) ShowWindow(Handle, 8);
            SetWindowPos(Handle, new IntPtr(-1), 0, 0, 0, 0, 0x1 | 0x2 | 0x10 | 0x40);   // mostra por cima, sem ativar
            sombra.Atras(Handle);
            naTela = true; ouvinte.Atenta = true;
        }
        if (abertura != null) MoverRastro(agora);
    }

    // ---- mouse e botões

    protected virtual Point Mouse() { return Cursor.Position; }

    void VerMouse(double agora)
    {
        Point m = Mouse(); Point c = CantoDaJanela;
        float x = m.X - c.X, y = m.Y - c.Y, dx = x - larg / 2f, dy = y - lado / 2f;
        RectangleF b = Barra(0);
        bool naBola = dx * dx + dy * dy < Raio * Raio;
        // Com os botões à mostra, o caminho até eles também conta, para não sumirem no meio.
        bool naBarra = barra > .1f && x >= b.Left - 6 && x <= b.Right + 6 && y >= lado / 2f && y <= b.Bottom + 6;
        if (naBola || naBarra) mouseVistoEm = Math.Max(mouseVistoEm, agora);
        if (arrastando) return;
        sobre = Botao.Nenhum;
        if (barra < .3f) return;
        for (int i = 0; i < Botoes; i++)
            if ((i == 0 || (!trancada && tranca < .4f)) && LugarDoBotao(i).Contains(x, y)) sobre = (Botao)i;
    }

    RectangleF LugarDoBotao(int i)
    {
        // O cadeado acompanha a ponta da barra: desliza do canto para o meio e volta.
        RectangleF b = Barra(i == 0 ? tranca : 0);
        return new RectangleF(b.Left + 4 * dpi + i * LadoB, b.Top + 2 * dpi, LadoB, LadoB);
    }

    void Trancar()
    {
        trancada = !trancada; Guardar();
        mouseVistoEm = tempo.Elapsed.TotalSeconds + .9;   // dá tempo de ver o cadeado ir e voltar
    }

    void DesenharBotoes()
    {
        RectangleF b = Barra(tranca);
        using (var fundo = new SolidBrush(Color.FromArgb((int)(220 * barra), 24, 22, 22)))
        using (GraphicsPath f = Icones.Arredondado(b, b.Height / 2)) pincel.FillPath(fundo, f);
        for (int i = 0; i < Botoes; i++)
        {
            RectangleF q = LugarDoBotao(i);
            int a = (int)(255 * barra * (i == 0 ? 1 : Math.Max(0, 1 - tranca * 2.5f)));
            if (a == 0) continue;
            var botao = (Botao)i; bool aceso = sobre == botao || (arrastando && botao == Botao.Mover);
            bool noLimite = (botao == Botao.Menor && tamanhoAlvo <= MenorTamanho) || (botao == Botao.Maior && tamanhoAlvo >= MaiorTamanho);
            if (aceso)
                using (var luz = new SolidBrush(Color.FromArgb(a, Cor.Escolhida.Destaque)))
                    pincel.FillEllipse(luz, q.X + 1, q.Y + 1, q.Width - 2, q.Height - 2);
            GraphicsState antes = pincel.Save();
            pincel.TranslateTransform(q.X + q.Width / 2, q.Y + q.Height / 2); pincel.ScaleTransform(dpi, dpi);
            using (var lapis = new Pen(Color.FromArgb(noLimite ? a / 3 : a, aceso ? Cor.Escolhida.Tinta : Color.White), 1.9f) { StartCap = LineCap.Round, EndCap = LineCap.Round, LineJoin = LineJoin.Round })
                Icones.Desenhar(pincel, botao, trancada, lapis);
            pincel.Restore(antes);
        }
        pincel.Flush();
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        if (e.Button != MouseButtons.Left) return;
        if (abertura != null) { EncerrarAbertura(tempo.Elapsed.TotalSeconds); return; }   // clicar pula a entrada
        VerMouse(tempo.Elapsed.TotalSeconds);
        if (sobre == Botao.Cadeado) { Trancar(); return; }
        if (trancada) return;
        if (sobre == Botao.Menor) MudarTamanho(1 / 1.15f);
        else if (sobre == Botao.Maior) MudarTamanho(1.15f);
        else if (sobre == Botao.Minimizar) Alternar();
        else
        {
            // Arrasta pela própria bolinha ou pelo botão das setas.
            Point m = Mouse(); pega = new Point(m.X - centro.X, m.Y - centro.Y);
            arrastando = true; Capture = true;
        }
    }
    protected override void OnMouseMove(MouseEventArgs e)
    {
        Cursor = sobre == Botao.Mover || (sobre == Botao.Nenhum && !trancada) ? Cursors.SizeAll : sobre == Botao.Nenhum ? Cursors.Default : Cursors.Hand;
        if (!arrastando) return;
        Point m = Mouse(); centro = new Point(m.X - pega.X, m.Y - pega.Y);
    }
    protected override void OnMouseUp(MouseEventArgs e)
    {
        if (e.Button == MouseButtons.Left) Soltar();
    }
    protected override void OnMouseCaptureChanged(EventArgs e) { if (!Capture) Soltar(); }
    void Soltar()
    {
        if (!arrastando) return;
        arrastando = false; Capture = false;
        dpi = Math.Max(.5f, GetDpiForWindow(Handle) / 96f);
        centro = casa = DentroDaTela(centro); Guardar();
    }
    protected override void OnMouseWheel(MouseEventArgs e) { MudarTamanho(e.Delta > 0 ? 1.08f : 1 / 1.08f); }

    protected override void WndProc(ref Message m)
    {
        if (m.Msg == 0x21) { m.Result = new IntPtr(3); return; }   // clicar nela não tira o foco do outro programa
        if (m.Msg == 0x7B)                                         // botão direito
        {
            if (!Visible) return;   // sumiu bem na hora do clique
            // O menu precisa do foco para fechar ao clicar fora; depois o foco volta para onde estava.
            IntPtr antes = GetForegroundWindow();
            SetForegroundWindow(Handle);
            menuAberto = true; try { base.WndProc(ref m); } finally { menuAberto = false; }
            if (antes != IntPtr.Zero && !IsDisposed && GetForegroundWindow() == Handle) SetForegroundWindow(antes);
            return;
        }
        base.WndProc(ref m);
    }

    protected override void OnFormClosed(FormClosedEventArgs e)
    {
        relogio.Stop(); ouvinte.Parar(); icone.Visible = false; icone.Dispose();
        if (guia != null) guia.Dispose();
        if (painel != null) painel.Dispose();
        sombra.Dispose(); foreach (Gotinha g in rastro) g.Dispose();
        if (registro != null) registro.Dispose();
        base.OnFormClosed(e);
    }
}

// ---------------------------------------------------------------- som

// Pergunta ao Windows quais programas usam o alto-falante e o microfone e lê o volume só do app do Claude.
// Conversa por voz = o app do Claude com o microfone E o alto-falante abertos ao mesmo tempo.
class OuvinteDoClaude
{
    const int EntreProcuras = 1000;      // ms
    const double Tolerancia = 3;         // s: uma falha rápida não faz a bolinha sumir

    volatile bool parar; volatile float pico; volatile bool conversando;
    public float Pico { get { return pico; } }
    public bool Conversando { get { return conversando; } }
    // Só é chamada nova se o alto-falante do app chegou a fechar desde a última; desligar e ligar o microfone não conta.
    volatile bool saidaFechou = true;
    public volatile bool Atenta;   // só mede o volume com a bolinha na tela
    public bool ChamadaNova() { bool nova = saidaFechou; saidaFechou = false; return nova; }

    readonly List<object> medidores = new List<object>();
    readonly Dictionary<int, bool> ehClaude = new Dictionary<int, bool>();
    bool saidaAberta, microfoneAberto;

    public void Iniciar()
    {
        var t = new Thread(Rodar) { IsBackground = true, Name = "som" };
        t.SetApartmentState(ApartmentState.MTA); t.Start();
    }
    public void Parar() { parar = true; }

    void Rodar()
    {
        var relogio = Stopwatch.StartNew(); long proxima = 0; double vistoEm = -100;
        while (!parar)
        {
            if (relogio.ElapsedMilliseconds >= proxima)
            {
                try { Procurar(); }
                catch (COMException) { Soltar(); }   // aparelho de som trocado no meio: tenta de novo
                catch (InvalidCastException) { Soltar(); }
                double s = relogio.Elapsed.TotalSeconds;
                if (saidaAberta && microfoneAberto) vistoEm = s;
                if (!saidaAberta) saidaFechou = true;
                conversando = s - vistoEm < Tolerancia;
                proxima = relogio.ElapsedMilliseconds + EntreProcuras;
            }
            float maior = 0;
            bool medir = conversando && Atenta;
            if (medir)
                foreach (object m in medidores)
                {
                    float v;
                    if (((IMedidor)m).Pico(out v) == 0 && v > maior) maior = v;
                }
            pico = maior;
            Thread.Sleep(medir ? 15 : EntreProcuras);
        }
        Soltar();
    }

    void Soltar()
    {
        foreach (object o in medidores) Marshal.ReleaseComObject(o);
        medidores.Clear(); saidaAberta = microfoneAberto = false;
    }

    void Procurar()
    {
        Soltar();
        var lista = (IEnumerador)new MMDeviceEnumerator();
        try
        {
            // Sem o microfone aberto não há conversa: nem olha os alto-falantes (a parte mais demorada),
            // a não ser para notar que a chamada anterior terminou.
            microfoneAberto = Sessoes(lista, 1, false);
            if (microfoneAberto || !saidaFechou) saidaAberta = Sessoes(lista, 0, true);
        }
        finally { Marshal.ReleaseComObject(lista); }
    }

    // fluxo 0 = alto-falantes, 1 = microfones. Devolve se o app do Claude tem algum aberto.
    bool Sessoes(IEnumerador lista, int fluxo, bool guardar)
    {
        bool aberta = false; IColecao aparelhos; int n;
        if (lista.EnumAudioEndpoints(fluxo, 1, out aparelhos) != 0) return false;
        aparelhos.GetCount(out n);
        for (int i = 0; i < n; i++)
        {
            IAparelho ap; object ger; ISessoes ses; int q; Guid id = typeof(IGerente).GUID;
            if (aparelhos.Item(i, out ap) != 0) continue;
            if (ap.Activate(ref id, 23, IntPtr.Zero, out ger) == 0)
            {
                if (((IGerente)ger).GetSessionEnumerator(out ses) == 0)
                {
                    ses.GetCount(out q);
                    for (int j = 0; j < q; j++)
                    {
                        object s; int pid, estado;
                        if (ses.GetSession(j, out s) != 0) continue;
                        var c = (ISessao)s; bool usar = false;
                        c.GetProcessId(out pid);
                        if (pid != 0 && c.GetState(out estado) == 0 && estado == 1 && EhAppDoClaude(pid)) { aberta = true; usar = guardar; }
                        if (usar) medidores.Add(s); else Marshal.ReleaseComObject(s);
                    }
                    Marshal.ReleaseComObject(ses);
                }
                Marshal.ReleaseComObject(ger);
            }
            Marshal.ReleaseComObject(ap);
        }
        Marshal.ReleaseComObject(aparelhos);
        return aberta;
    }

    bool EhAppDoClaude(int pid)
    {
        bool r; if (ehClaude.TryGetValue(pid, out r)) return r;
        if (ehClaude.Count > 200) ehClaude.Clear();
        IntPtr h = OpenProcess(0x1000, false, pid);
        if (h != IntPtr.Zero)
        {
            var nome = new StringBuilder(1024); int tam = nome.Capacity;
            if (QueryFullProcessImageName(h, 0, nome, ref tam))
            {
                string c = nome.ToString();
                // O app do computador; a pasta "claude-code" é a ferramenta de linha de comando, que não fala.
                r = c.EndsWith("\\claude.exe", StringComparison.OrdinalIgnoreCase) && c.IndexOf("\\claude-code\\", StringComparison.OrdinalIgnoreCase) < 0;
            }
            CloseHandle(h);
        }
        ehClaude[pid] = r; return r;
    }

    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(int acesso, bool herda, int pid);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool QueryFullProcessImageName(IntPtr h, int f, StringBuilder s, ref int tam);
}

[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumerator { }
[ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IEnumerador { [PreserveSig] int EnumAudioEndpoints(int fluxo, int estados, out IColecao c); }
[ComImport, Guid("0BD7A1BE-7A1A-44DB-8397-CC5392387B5E"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IColecao { [PreserveSig] int GetCount(out int n); [PreserveSig] int Item(int i, out IAparelho a); }
[ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IAparelho { [PreserveSig] int Activate(ref Guid id, int ctx, IntPtr p, [MarshalAs(UnmanagedType.IUnknown)] out object o); }
[ComImport, Guid("77AA99A0-1BD6-484F-8BC7-2C654C9A9B6F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IGerente { void a1(); void a2(); [PreserveSig] int GetSessionEnumerator(out ISessoes s); }
[ComImport, Guid("E2F5BB11-0570-40CA-ACDD-3AA01277DEE8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface ISessoes { [PreserveSig] int GetCount(out int n); [PreserveSig] int GetSession(int i, [MarshalAs(UnmanagedType.IUnknown)] out object s); }
[ComImport, Guid("BFB7FF88-7239-4FC9-8FA2-07C950BE9C6D"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface ISessao
{
    [PreserveSig] int GetState(out int estado);
    void b1(); void b2(); void b3(); void b4(); void b5(); void b6(); void b7(); void b8(); void b9(); void b10();
    [PreserveSig] int GetProcessId(out int pid);
}
[ComImport, Guid("C02216F6-8C67-4B5B-9D00-D008E73E0064"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMedidor { [PreserveSig] int Pico(out float v); }
