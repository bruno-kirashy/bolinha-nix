// O guia da primeira vez: uma telinha escura com a bolinha no meio mostrando cada função.
// Passa para o lado com as setas, as bolinhas de baixo, a rodinha do mouse ou o teclado.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Runtime.InteropServices;
using System.Windows.Forms;

// Uma opção que a pessoa pode ligar e desligar no guia e no Menu.
class Opcao
{
    public string Nome; public Func<bool> Ligada; public Action Trocar;
    public float Posicao = -1;   // do botão deslizante: 0 desligado, 1 ligado
    public void Andar(float dt)
    {
        float alvo = Ligada() ? 1 : 0;
        Posicao = Posicao < 0 ? alvo : Posicao + (alvo - Posicao) * (1 - (float)Math.Exp(-dt / .07f));
    }
}

// A base das telinhas escuras: o guia e o Menu. Tudo é medido em pontos e escalado na hora de desenhar.
abstract class Telinha : Form
{
    protected static readonly Color Fundo = Color.FromArgb(22, 22, 24), Claro = Color.FromArgb(245, 245, 247), Apagado = Color.FromArgb(174, 174, 182);
    protected static Color Destaque { get { return Cor.Escolhida.Destaque; } }   // acompanha a cor da bolinha
    protected float dpi = 1; protected Point mouse = new Point(-1, -1); Point pega; bool arrastando;

    protected Telinha(string titulo)
    {
        Text = titulo; FormBorderStyle = FormBorderStyle.None; StartPosition = FormStartPosition.Manual;
        AutoScaleMode = AutoScaleMode.None; BackColor = Fundo; TopMost = true; KeyPreview = true;
        SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.UserPaint, true);
    }

    protected override CreateParams CreateParams { get { CreateParams p = base.CreateParams; p.ClassStyle |= 0x20000; return p; } }   // sombra do Windows

    // No meio da tela, e cabendo até em tela pequena
    protected void Acomodar(float larg, float alt, Rectangle t)
    {
        dpi = Math.Max(.5f, GetDpiForWindow(Handle) / 96f);
        dpi = Math.Min(dpi, Math.Min(t.Width / larg, t.Height / alt));
        Bounds = new Rectangle(t.Left + (int)(t.Width - larg * dpi) / 2, t.Top + (int)(t.Height - alt * dpi) / 2, (int)(larg * dpi), (int)(alt * dpi));
        int redonda = 2; DwmSetWindowAttribute(Handle, 33, ref redonda, 4);   // cantos redondos no Windows 11
    }

    protected Font Fonte(string nome, float tam) { return new Font(nome, tam * dpi, FontStyle.Regular, GraphicsUnit.Pixel); }
    protected RectangleF Px(RectangleF r) { return new RectangleF(r.X * dpi, r.Y * dpi, r.Width * dpi, r.Height * dpi); }
    protected PointF Mouse() { return new PointF(mouse.X / dpi, mouse.Y / dpi); }
    protected static Color Mistura(Color a, Color b, float k) { return Color.FromArgb((int)(a.R + (b.R - a.R) * k), (int)(a.G + (b.G - a.G) * k), (int)(a.B + (b.B - a.B) * k)); }

    protected void Centro(Graphics g, string s, Font f, Color cor, RectangleF r) { Escrever(g, s, f, cor, r, StringAlignment.Center); }
    protected void Esquerda(Graphics g, string s, Font f, Color cor, RectangleF r) { Escrever(g, s, f, cor, r, StringAlignment.Near); }
    void Escrever(Graphics g, string s, Font f, Color cor, RectangleF r, StringAlignment lado)
    {
        using (var b = new SolidBrush(cor)) using (var m = new StringFormat { Alignment = lado, LineAlignment = StringAlignment.Center }) g.DrawString(s, f, b, Px(r), m);
    }

    // k: 0 desligado, 1 ligado. a: transparência
    protected void DesenharInterruptor(Graphics g, float x, float y, float k, float a)
    {
        using (var b = new SolidBrush(Color.FromArgb((int)(255 * a), Mistura(Color.FromArgb(72, 72, 78), Destaque, k)))) using (var f = Icones.Arredondado(Px(new RectangleF(x, y, 42, 24)), 12 * dpi)) g.FillPath(b, f);
        using (var b = new SolidBrush(Color.FromArgb((int)(255 * a), Mistura(Color.White, Cor.Escolhida.Tinta, k)))) g.FillEllipse(b, Px(new RectangleF(x + 3 + 18 * k, y + 3, 18, 18)));
    }

    protected void DesenharCor(Graphics g, Cor c, float x, float y, float raio, int alfa, bool escolhida)
    {
        RectangleF bola = Px(new RectangleF(x - raio, y - raio, raio * 2, raio * 2));
        using (var b = new LinearGradientBrush(RectangleF.Inflate(bola, 1, 1), Color.FromArgb(alfa, c.Claro), Color.FromArgb(alfa, c.Escuro), 55f)) g.FillEllipse(b, bola);
        if (!c.Fio.IsEmpty) using (var p = new Pen(Color.FromArgb(alfa, c.Fio), dpi)) g.DrawEllipse(p, bola);
        if (!c.Vidro.IsEmpty)
            using (var luz = new LinearGradientBrush(RectangleF.Inflate(bola, 2, 2), Color.FromArgb(0, c.Vidro), Color.FromArgb(alfa, c.Vidro), 45f))
            {
                luz.Blend = new Blend { Positions = new[] { 0, .45f, .8f, 1 }, Factors = new[] { 0, .15f, 1, 1 } };
                using (var p = new Pen(luz, 2.4f * dpi)) g.DrawEllipse(p, RectangleF.Inflate(bola, -1.2f * dpi, -1.2f * dpi));
            }
        if (escolhida) using (var p = new Pen(Color.FromArgb(alfa, Claro), 2 * dpi)) g.DrawEllipse(p, Px(new RectangleF(x - 19, y - 19, 38, 38)));
    }

    protected abstract bool Clicavel(PointF m);
    protected void Pegar(Point p) { arrastando = true; pega = p; }   // arrastar pelo fundo muda a telinha de lugar
    protected override void OnMouseMove(MouseEventArgs e)
    {
        if (arrastando) { Location = new Point(Left + e.X - pega.X, Top + e.Y - pega.Y); return; }
        mouse = e.Location; Cursor = Clicavel(Mouse()) ? Cursors.Hand : Cursors.Default;
    }
    protected override void OnMouseUp(MouseEventArgs e) { arrastando = false; }
    protected override void OnMouseLeave(EventArgs e) { mouse = new Point(-1, -1); }

    [DllImport("user32.dll")] static extern int GetDpiForWindow(IntPtr h);
    [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr h, int qual, ref int valor, int tam);
}

unsafe class Guia : Telinha
{
    class Pagina { public string Titulo, Texto, Nota; public Opcao[] Opcoes; public bool Cores; }

    // O que a bolinha está fazendo numa página
    struct Cena
    {
        public float X, Escala, Alfa, Pico, Barra, Tranca, Legenda; public int Aceso;
        public static Cena Misturar(Cena a, Cena b, float k)
        {
            return new Cena
            {
                X = a.X + (b.X - a.X) * k, Escala = a.Escala + (b.Escala - a.Escala) * k, Alfa = a.Alfa + (b.Alfa - a.Alfa) * k,
                Pico = a.Pico + (b.Pico - a.Pico) * k, Barra = a.Barra + (b.Barra - a.Barra) * k,
                Tranca = a.Barra < .01f ? b.Tranca : b.Barra < .01f ? a.Tranca : a.Tranca + (b.Tranca - a.Tranca) * k,
                Legenda = a.Legenda + (b.Legenda - a.Legenda) * k, Aceso = k < .5f ? a.Aceso : b.Aceso
            };
        }
    }

    const float Larg = 720, Alt = 500, BolaY = 150, RaioBola = 60;

    readonly List<Pagina> paginas = new List<Pagina>();
    readonly string frase; readonly Bola bola = new Bola(); readonly Suave suave = new Suave();
    readonly Timer relogio = new Timer { Interval = 15 };
    readonly System.Diagnostics.Stopwatch tempo = System.Diagnostics.Stopwatch.StartNew();
    float posicao; int atual; double ultimo, trocouEm;
    Bitmap folha; Font fTitulo, fTexto, fMenor, fLegenda, fNota;

    readonly Action<int> mudarCor;

    public Guia(string frase, Action<int> mudarCor, Opcao falar, Opcao natural, Opcao comWindows) : base("Nix: como usar")
    {
        this.frase = frase; this.mudarCor = mudarCor;
        Por(frase, "Eu apareço quando você conversa por voz com o Claude no computador e me mexo conforme ele fala.");
        Por("Só nas conversas", "Apareço quando a chamada começa e sumo quando ela termina. No resto do tempo, espero no ícone perto do relógio.");
        Por("Passe o mouse em mim", "Aparecem os botões: cadeado, diminuir, aumentar, mudar de lugar e minimizar. Com o botão direito, você abre o Menu.");
        Por("Do seu tamanho, no seu lugar", "Me arraste para onde quiser e use a rodinha do mouse para mudar o tamanho. Eu guardo a sua escolha.");
        Por("Da cor que você quiser", "Escolha uma cor. Para trocar depois, abra o Menu.");
        paginas[paginas.Count - 1].Cores = true;
        Por("Trave com o cadeado", "Assim eu não saio do lugar nem mudo de tamanho sem querer. Continuo reagindo à voz do mesmo jeito.");
        Por("Com voz ou sem voz", "Eu me apresento no começo de cada chamada, só com o texto. Se quiser me ouvir, ligue a voz. Dá para mudar no Menu.", falar, natural);
        paginas[paginas.Count - 1].Nota = "A voz pode dar retorno na caixa de som: o microfone ouve, e o Claude acha que é você. Com fone, não.";
        Por("Sempre por perto", "Ligue para eu abrir junto com o Windows, sem aparecer na tela. Sem isso, me abra depois de ligar o computador.", comWindows);
        Por("Seu áudio fica com você", "Não gravo, não envio áudio e não gasto tokens: só leio o volume do app do Claude. Para rever este guia, abra o Menu.");
        relogio.Tick += delegate { Quadro(); };
    }

    void Por(string titulo, string texto, params Opcao[] opcoes) { paginas.Add(new Pagina { Titulo = titulo, Texto = texto, Opcoes = Array.FindAll(opcoes, o => o != null) }); }

    protected override void OnLoad(EventArgs e)
    {
        base.OnLoad(e);
        Acomodar(Larg, Alt, Screen.PrimaryScreen.WorkingArea);
        int n = 2 * (int)Math.Ceiling(RaioBola * dpi * 1.75f);
        folha = new Bitmap(n, n, PixelFormat.Format32bppPArgb);
        fTitulo = Fonte("Segoe UI Semibold", 25); fTexto = Fonte("Segoe UI", 15.5f); fMenor = Fonte("Segoe UI", 14); fNota = Fonte("Segoe UI", 12); fLegenda = Fonte("Segoe UI Semibold", 14.5f);
        relogio.Start();
    }

    // ---- lugares na tela (em pontos; o desenho todo é escalado)

    static RectangleF Seta(int lado) { return new RectangleF(lado < 0 ? 24 : Larg - 24 - 44, BolaY - 22, 44, 44); }
    RectangleF Ponto(int i) { return new RectangleF(Larg / 2 + (i - (paginas.Count - 1) / 2f) * 20 - 10, 454, 20, 20); }
    // As chaves de uma página ficam lado a lado
    static RectangleF Chave(int i, int quantas) { float w = quantas == 1 ? 320 : 250; return new RectangleF(Larg / 2 + (i - quantas / 2f) * w + (quantas > 1 ? 24 : 0), 389, w, 40); }
    Opcao OpcaoEm(PointF m)
    {
        Opcao[] o = paginas[atual].Opcoes;
        for (int i = 0; i < o.Length; i++) if (Chave(i, o.Length).Contains(m)) return o[i];
        return null;
    }
    // Bolinhas de cor, lado a lado, com o nome embaixo
    static RectangleF Amostra(int i) { return new RectangleF(Larg / 2 + (i - (Cor.Todas.Length - 1) / 2f) * 68 - 32, 378, 64, 60); }
    int CorEm(PointF m)
    {
        if (paginas[atual].Cores) for (int i = 0; i < Cor.Todas.Length; i++) if (Amostra(i).Contains(m)) return i;
        return -1;
    }
    static readonly RectangleF Pular = new RectangleF(Larg - 84, 14, 68, 30), Comecar = new RectangleF(Larg / 2 - 75, 396, 150, 42);
    bool Ultima { get { return atual == paginas.Count - 1; } }

    // ---- animação

    static float Macio(double k) { k = Math.Max(0, Math.Min(1, k)); return (float)(k * k * (3 - 2 * k)); }

    Cena CenaDa(int p, double t)
    {
        var c = new Cena { Escala = 1, Alfa = 1, Aceso = -1 };
        float fala = Janela.FalaSimulada(t);
        switch (p)
        {
            case 1:   // aparece, fala e some
                double v = t % 5; float s = Macio(v / .5) * (1 - Macio((v - 3.6) / .5));
                c.Alfa = s; c.Escala = .7f + .3f * s; c.Pico = v > .6 && v < 3.4 ? Janela.FalaSimulada(v) : 0; break;
            case 2: c.Barra = 1; c.Aceso = (int)(t / .9) % 5; break;
            case 3: c.X = 120 * (float)Math.Sin(t * 1.1); c.Escala = 1 + .3f * (float)Math.Sin(t * .75); break;
            case 5: double u = t % 4.6; c.Barra = 1; c.Tranca = Macio((u - 1.2) / .4) * (1 - Macio((u - 4.1) / .4)); c.Pico = fala * .8f; c.Aceso = u > .8 && u < 1.3 ? 0 : -1; break;
            case 6: c.Legenda = 1; c.Pico = paginas[6].Opcoes[0].Ligada() ? fala : 0; break;
            case 7: c.Escala = .9f; break;
            default: c.Pico = fala; break;
        }
        return c;
    }

    void Quadro()
    {
        double agora = tempo.Elapsed.TotalSeconds; float dt = (float)Math.Min(.1, agora - ultimo); ultimo = agora;
        posicao += (atual - posicao) * (1 - (float)Math.Exp(-dt / .11f));
        if (Math.Abs(atual - posicao) < .002f) posicao = atual;
        foreach (Pagina p in paginas)
            foreach (Opcao o in p.Opcoes) o.Andar(dt);
        cena = Cena.Misturar(CenaDa((int)posicao, agora - trocouEm), CenaDa(Math.Min(paginas.Count - 1, (int)posicao + 1), agora - trocouEm), posicao - (int)posicao);
        suave.Passo(cena.Pico, dt);
        BitmapData d = folha.LockBits(new Rectangle(0, 0, folha.Width, folha.Height), ImageLockMode.WriteOnly, PixelFormat.Format32bppPArgb);
        bola.Desenhar((uint*)d.Scan0, folha.Width, folha.Width, RaioBola * dpi * Math.Min(1.3f, cena.Escala), suave.Nivel * .8f, dt);
        folha.UnlockBits(d);
        Invalidate();
    }
    Cena cena = new Cena { Escala = 1, Alfa = 1, Aceso = -1 };

    void Ir(int p)
    {
        p = Math.Max(0, Math.Min(paginas.Count - 1, p));
        if (p == atual) return;
        atual = p; trocouEm = tempo.Elapsed.TotalSeconds;
    }

    // ---- desenho

    protected override void OnPaint(PaintEventArgs e)
    {
        Graphics g = e.Graphics; g.SmoothingMode = SmoothingMode.AntiAlias; g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
        if (folha == null) return;

        // Bolinha
        using (var ia = new ImageAttributes())
        {
            var m = new ColorMatrix { Matrix33 = Math.Max(0, Math.Min(1, cena.Alfa)) }; ia.SetColorMatrix(m);
            int n = folha.Width; float cx = (Larg / 2 + cena.X) * dpi, cy = BolaY * dpi;
            if (cena.Alfa > .01f) g.DrawImage(folha, new Rectangle((int)(cx - n / 2f), (int)(cy - n / 2f), n, n), 0, 0, n, n, GraphicsUnit.Pixel, ia);
        }

        // Textos: cada página entra pelo lado e some no caminho
        using (var meio = new StringFormat { Alignment = StringAlignment.Center })
            for (int i = 0; i < paginas.Count; i++)
            {
                float longe = i - posicao, a = 1 - Math.Min(1, Math.Abs(longe) * 1.6f);
                if (a <= .01f) continue;
                float x = Larg / 2 + longe * 260;
                using (var b = new SolidBrush(Color.FromArgb((int)(255 * a), Claro)))
                    g.DrawString(paginas[i].Titulo, fTitulo, b, Px(new RectangleF(x - 280, 292, 560, 38)), meio);
                using (var b = new SolidBrush(Color.FromArgb((int)(255 * a), Apagado)))
                    g.DrawString(paginas[i].Texto, fTexto, b, Px(new RectangleF(x - 245, 335, 490, 70)), meio);
                int quantas = paginas[i].Opcoes.Length;
                for (int k = 0; k < quantas; k++) { RectangleF c = Chave(k, quantas); DesenharChave(g, paginas[i].Opcoes[k], x - Larg / 2 + c.X + c.Width / 2, a); }
                if (paginas[i].Cores) for (int k = 0; k < Cor.Todas.Length; k++) DesenharAmostra(g, k, x - Larg / 2, a);
                if (paginas[i].Nota != null) Centro(g, paginas[i].Nota, fNota, Color.FromArgb((int)(255 * a), 142, 142, 150), new RectangleF(x - 300, 430, 600, 20));
                if (i == paginas.Count - 1) DesenharComecar(g, x, a);
            }

        g.ScaleTransform(dpi, dpi);
        if (cena.Barra > .01f) DesenharBarra(g);
        for (int i = 0; i < paginas.Count; i++)
        {
            RectangleF r = Ponto(i); float perto = 1 - Math.Min(1, Math.Abs(i - posicao)), raio = 3.5f + 1.5f * perto;
            bool sobre = r.Contains(Mouse());
            using (var b = new SolidBrush(Mistura(Color.FromArgb(sobre ? 130 : 78, sobre ? 130 : 78, sobre ? 138 : 84), Destaque, perto)))
                g.FillEllipse(b, r.X + r.Width / 2 - raio, r.Y + r.Height / 2 - raio, raio * 2, raio * 2);
        }
        if (atual > 0) DesenharSeta(g, -1);
        if (!Ultima) DesenharSeta(g, 1);
        g.ResetTransform();

        if (cena.Legenda > .01f)
        {
            float w = g.MeasureString(frase, fLegenda).Width / dpi + 26; var b = new RectangleF(Larg / 2 - w / 2, BolaY + 86, w, 30); int a = (int)(255 * cena.Legenda);
            using (var f = new SolidBrush(Color.FromArgb(a, 44, 44, 48))) using (var c = Icones.Arredondado(Px(b), 15 * dpi)) g.FillPath(f, c);
            Centro(g, frase, fLegenda, Color.FromArgb(a, Claro), b);
        }
        if (!Ultima) Centro(g, "Pular", fMenor, Pular.Contains(Mouse()) ? Claro : Color.FromArgb(132, 132, 140), Pular);
    }

    void DesenharSeta(Graphics g, int lado)
    {
        RectangleF r = Seta(lado); bool sobre = r.Contains(Mouse());
        using (var b = new SolidBrush(sobre ? Color.FromArgb(56, 56, 61) : Color.FromArgb(36, 36, 40))) g.FillEllipse(b, r);
        float x = r.X + r.Width / 2 + lado * 2.5f, y = r.Y + r.Height / 2;
        using (var p = new Pen(Claro, 2) { StartCap = LineCap.Round, EndCap = LineCap.Round, LineJoin = LineJoin.Round })
            g.DrawLines(p, new[] { new PointF(x - lado * 5.5f, y - 7), new PointF(x + lado * 1.5f, y), new PointF(x - lado * 5.5f, y + 7) });
    }

    void DesenharChave(Graphics g, Opcao o, float centro, float a)
    {
        float w = g.MeasureString(o.Nome, fMenor).Width / dpi, x = centro - (w + 12 + 42) / 2, y = Chave(0, 1).Y + 8, k = Math.Max(0, o.Posicao);
        using (var b = new SolidBrush(Color.FromArgb((int)(255 * a), Claro))) g.DrawString(o.Nome, fMenor, b, Px(new RectangleF(x, y + 2, w + 8, 24)));
        DesenharInterruptor(g, x + w + 12, y, k, a);
    }

    void DesenharAmostra(Graphics g, int i, float desvio, float a)
    {
        RectangleF r = Amostra(i); Cor c = Cor.Todas[i]; bool sobre = r.Contains(Mouse()), escolhida = i == Cor.Atual;
        float x = r.X + r.Width / 2 + desvio; int alfa = (int)(255 * a);
        DesenharCor(g, c, x, r.Y + 20, sobre ? 15.5f : 14, alfa, escolhida);
        Centro(g, c.Nome, fNota, Color.FromArgb(alfa, escolhida || sobre ? Claro : Apagado), new RectangleF(x - 42, r.Y + 42, 84, 18));
    }

    void DesenharComecar(Graphics g, float centro, float a)
    {
        var r = new RectangleF(centro - Comecar.Width / 2, Comecar.Y, Comecar.Width, Comecar.Height);
        Color cor = r.Contains(Mouse()) ? Mistura(Destaque, Color.White, .16f) : Destaque;
        using (var b = new SolidBrush(Color.FromArgb((int)(255 * a), cor))) using (var f = Icones.Arredondado(Px(r), r.Height / 2 * dpi)) g.FillPath(b, f);
        Centro(g, "Começar", fLegenda, Color.FromArgb((int)(255 * a), Cor.Escolhida.Letra), r);
    }

    // Os mesmos botões que aparecem embaixo da bolinha de verdade
    void DesenharBarra(Graphics g)
    {
        const float L = 32; float w = (5 - 4 * cena.Tranca) * L + 8, inteiro = 5 * L + 8; int a = (int)(255 * cena.Barra);
        var b = new RectangleF(Larg / 2 - w / 2, BolaY + 84, w, L + 4);
        using (var f = new SolidBrush(Color.FromArgb(a, 44, 44, 48))) using (var c = Icones.Arredondado(b, b.Height / 2)) g.FillPath(f, c);
        for (int i = 0; i < 5; i++)
        {
            int ai = i == 0 ? a : (int)(a * Math.Max(0, 1 - cena.Tranca * 2.5f)); if (ai == 0) continue;
            float x = i == 0 ? b.X + 4 : Larg / 2 - inteiro / 2 + 4 + i * L, y = b.Y + 2;
            if (cena.Aceso == i) using (var f = new SolidBrush(Color.FromArgb(ai, Destaque))) g.FillEllipse(f, x + 1, y + 1, L - 2, L - 2);
            GraphicsState antes = g.Save(); g.TranslateTransform(x + L / 2, y + L / 2);
            using (var p = new Pen(Color.FromArgb(ai, cena.Aceso == i ? Cor.Escolhida.Tinta : Color.White), 1.9f) { StartCap = LineCap.Round, EndCap = LineCap.Round, LineJoin = LineJoin.Round }) Icones.Desenhar(g, (Botao)i, cena.Tranca > .5f, p);
            g.Restore(antes);
        }
    }

    // ---- mouse e teclado

    protected override bool Clicavel(PointF m)
    {
        if ((atual > 0 && Seta(-1).Contains(m)) || (!Ultima && (Seta(1).Contains(m) || Pular.Contains(m)))) return true;
        if ((Ultima && Comecar.Contains(m)) || OpcaoEm(m) != null || CorEm(m) >= 0) return true;
        for (int i = 0; i < paginas.Count; i++) if (Ponto(i).Contains(m)) return true;
        return false;
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        if (e.Button != MouseButtons.Left) return;
        mouse = e.Location; PointF m = Mouse();
        if (atual > 0 && Seta(-1).Contains(m)) Ir(atual - 1);
        else if (!Ultima && Seta(1).Contains(m)) Ir(atual + 1);
        else if (!Ultima && Pular.Contains(m)) Close();
        else if (Ultima && Comecar.Contains(m)) Close();
        else if (OpcaoEm(m) != null) OpcaoEm(m).Trocar();
        else if (CorEm(m) >= 0) mudarCor(CorEm(m));
        else
        {
            for (int i = 0; i < paginas.Count; i++) if (Ponto(i).Contains(m)) { Ir(i); return; }
            Pegar(e.Location);
        }
    }
    protected override void OnMouseWheel(MouseEventArgs e)
    {
        if (tempo.Elapsed.TotalSeconds - trocouEm > .25) Ir(atual + (e.Delta < 0 ? 1 : -1));
    }
    protected override bool ProcessCmdKey(ref Message msg, Keys k)
    {
        if (k == Keys.Right || k == Keys.PageDown) Ir(atual + 1);
        else if (k == Keys.Left || k == Keys.PageUp) Ir(atual - 1);
        else if (k == Keys.Space && paginas[atual].Opcoes.Length > 0) paginas[atual].Opcoes[0].Trocar();
        else if (k == Keys.Space && paginas[atual].Cores) mudarCor((Cor.Atual + 1) % Cor.Todas.Length);
        else if (k == Keys.Enter) { if (Ultima) Close(); else Ir(atual + 1); }
        else if (k == Keys.Escape) Close();
        else return base.ProcessCmdKey(ref msg, k);
        return true;
    }

    protected override void Dispose(bool tudo)
    {
        if (tudo)
        {
            relogio.Dispose();
            foreach (IDisposable d in new IDisposable[] { folha, fTitulo, fTexto, fMenor, fLegenda, fNota }) if (d != null) d.Dispose();
            folha = null;
        }
        base.Dispose(tudo);
    }
}
