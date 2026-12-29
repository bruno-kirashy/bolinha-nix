// O Menu da Nix: uma telinha só, com a bolinha no alto mostrando a cor e, embaixo, as opções.
// Passar o mouse numa cor mostra como ela fica; clicar escolhe.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Windows.Forms;

// Uma linha do Menu: ou tem uma chave de ligar e desligar, ou faz alguma coisa ao clicar.
class Linha { public string Nome, Nota; public Opcao Chave; public Action Fazer; public Func<string> Estado; }

unsafe class Painel : Telinha
{
    const float Larg = 500, BolaY = 100, RaioBola = 46, CoresY = 204, LinhasY = 272, AltLinha = 48, Vao = 12, Beira = 24;

    readonly List<Linha[]> grupos = new List<Linha[]>(); readonly List<Linha> linhas = new List<Linha>(); readonly List<RectangleF> lugares = new List<RectangleF>(), cartoes = new List<RectangleF>();
    readonly Action<int> mudarCor; readonly Rectangle area, bolinha; readonly float alt;
    readonly Bola bola = new Bola(); readonly Suave suave = new Suave();
    readonly Timer relogio = new Timer { Interval = 15 };
    readonly System.Diagnostics.Stopwatch tempo = System.Diagnostics.Stopwatch.StartNew();
    double ultimo, falaAte; int foco = -1;
    Bitmap folha; Font fNome, fLinha, fNota, fTopo;

    // area: a tela onde ela está. bolinha: o lugar da bolinha, para o Menu não abrir embaixo dela.
    public Painel(Action<int> mudarCor, Rectangle area, Rectangle bolinha, params Linha[][] grupos) : base("Nix: menu")
    {
        this.mudarCor = mudarCor; this.area = area; this.bolinha = bolinha;
        float y = LinhasY;
        foreach (Linha[] todas in grupos)
        {
            Linha[] g = Array.FindAll(todas, l => l != null); if (g.Length == 0) continue;
            this.grupos.Add(g); cartoes.Add(new RectangleF(Beira, y, Larg - 2 * Beira, g.Length * AltLinha));
            foreach (Linha l in g) { linhas.Add(l); lugares.Add(new RectangleF(Beira, y, Larg - 2 * Beira, AltLinha)); y += AltLinha; }
            y += Vao;
        }
        alt = y - Vao + Beira;
        relogio.Tick += delegate { Quadro(); };
    }

    protected override void OnLoad(EventArgs e)
    {
        base.OnLoad(e);
        Acomodar(Larg, alt, area);
        // Se cairia embaixo da bolinha, abre do lado dela em que há mais espaço.
        if (Bounds.IntersectsWith(bolinha))
        {
            int folga = (int)(16 * dpi), x = bolinha.Left - area.Left > area.Right - bolinha.Right ? bolinha.Left - folga - Width : bolinha.Right + folga;
            Left = Math.Max(area.Left, Math.Min(area.Right - Width, x));
        }
        int n = 2 * (int)Math.Ceiling(RaioBola * dpi * 1.5f);
        folha = new Bitmap(n, n, PixelFormat.Format32bppPArgb);
        fNome = Fonte("Segoe UI Semibold", 19); fLinha = Fonte("Segoe UI", 14.5f); fNota = Fonte("Segoe UI", 12); fTopo = Fonte("Segoe UI Semibold", 13.5f);
        relogio.Start();
    }

    // ---- lugares na tela

    static float Passo { get { return Math.Min(48, (Larg - 2 * Beira) / Cor.Todas.Length); } }
    static RectangleF Amostra(int i) { return new RectangleF(Larg / 2 + (i - (Cor.Todas.Length - 1) / 2f) * Passo - Passo / 2, CoresY, Passo, 48); }
    static int CorEm(PointF m) { for (int i = 0; i < Cor.Todas.Length; i++) if (Amostra(i).Contains(m)) return i; return -1; }
    int LinhaEm(PointF m) { for (int i = 0; i < lugares.Count; i++) if (lugares[i].Contains(m)) return i; return -1; }
    static readonly RectangleF Fechar = new RectangleF(Larg - 48, 14, 34, 34);

    void Quadro()
    {
        double agora = tempo.Elapsed.TotalSeconds; float dt = (float)Math.Min(.1, agora - ultimo); ultimo = agora;
        bool andando = false;
        foreach (Linha l in linhas) if (l.Chave != null) { l.Chave.Andar(dt); andando |= Math.Abs(l.Chave.Posicao - (l.Chave.Ligada() ? 1 : 0)) > .01f; }
        int vista = CorEm(Mouse()); bola.CorFixa = vista;
        if (vista >= 0) falaAte = agora + .3;   // ao mostrar uma cor, a bolinha se mexe como numa fala
        suave.Passo(agora < falaAte ? Janela.FalaSimulada(agora) : 0, dt);
        BitmapData d = folha.LockBits(new Rectangle(0, 0, folha.Width, folha.Height), ImageLockMode.WriteOnly, PixelFormat.Format32bppPArgb);
        bola.Desenhar((uint*)d.Scan0, folha.Width, folha.Width, RaioBola * dpi, suave.Nivel * .7f, dt);
        folha.UnlockBits(d);
        Invalidate();
        // Parado, ele só respira: metade dos quadros basta.
        int passo = andando || agora < falaAte || suave.Nivel > .01f || bola.Mexendo ? 15 : 33;
        if (relogio.Interval != passo) relogio.Interval = passo;
    }

    // ---- desenho

    protected override void OnPaint(PaintEventArgs e)
    {
        Graphics g = e.Graphics; g.SmoothingMode = SmoothingMode.AntiAlias; g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
        if (folha == null) return;
        PointF m = Mouse(); int n = folha.Width, vista = CorEm(m), aqui = LinhaEm(m);
        g.DrawImageUnscaled(folha, (int)(Larg / 2 * dpi - n / 2f), (int)(BolaY * dpi - n / 2f));
        Esquerda(g, "Menu", fTopo, Apagado, new RectangleF(Beira, 14, 120, 34));
        DesenharFechar(g, Fechar.Contains(m));

        Centro(g, Cor.Todas[vista >= 0 ? vista : Cor.Atual].Nome, fNome, Claro, new RectangleF(0, 170, Larg, 28));
        for (int i = 0; i < Cor.Todas.Length; i++) { RectangleF r = Amostra(i); DesenharCor(g, Cor.Todas[i], r.X + r.Width / 2, r.Y + r.Height / 2, i == vista ? 15.5f : 14, 255, i == Cor.Atual); }

        using (var b = new SolidBrush(Color.FromArgb(32, 32, 36)))
            foreach (RectangleF c in cartoes) using (var f = Icones.Arredondado(Px(c), 12 * dpi)) g.FillPath(b, f);
        int k = 0;
        foreach (Linha[] grupo in grupos)
            for (int i = 0; i < grupo.Length; i++, k++)
            {
                if (i > 0 && k != aqui && k - 1 != aqui) using (var p = new Pen(Color.FromArgb(48, 48, 53), dpi)) g.DrawLine(p, (Beira + 18) * dpi, lugares[k].Y * dpi, (Larg - Beira - 18) * dpi, lugares[k].Y * dpi);
                DesenharLinha(g, grupo[i], lugares[k], k == aqui, k == foco);
            }
    }

    void DesenharLinha(Graphics g, Linha l, RectangleF r, bool sobre, bool comFoco)
    {
        if (sobre || comFoco)
            using (var f = Icones.Arredondado(Px(RectangleF.Inflate(r, -4, -4)), 9 * dpi))
            {
                if (sobre) using (var b = new SolidBrush(Color.FromArgb(46, 46, 51))) g.FillPath(b, f);
                if (comFoco) using (var p = new Pen(Destaque, 1.5f * dpi)) g.DrawPath(p, f);
            }
        float x = r.X + 18, w = r.Width - 36;
        if (l.Nota == null) Esquerda(g, l.Nome, fLinha, Claro, new RectangleF(x, r.Y, w, r.Height));
        else
        {
            Esquerda(g, l.Nome, fLinha, Claro, new RectangleF(x, r.Y + 5, w, 21));
            Esquerda(g, l.Nota, fNota, Color.FromArgb(150, 150, 158), new RectangleF(x, r.Y + 25, w, 17));
        }
        if (l.Chave != null) { DesenharInterruptor(g, r.Right - 18 - 42, r.Y + r.Height / 2 - 12, Math.Max(0, l.Chave.Posicao), 1); return; }
        string estado = l.Estado == null ? null : l.Estado();
        if (estado != null)
            using (var b = new SolidBrush(Color.FromArgb(150, 150, 158))) using (var m = new StringFormat { Alignment = StringAlignment.Far, LineAlignment = StringAlignment.Center })
                g.DrawString(estado, fNota, b, Px(new RectangleF(x, r.Y, w - 20, r.Height)), m);
        float sx = r.Right - 24, sy = r.Y + r.Height / 2;
        using (var p = new Pen(Color.FromArgb(130, 130, 138), 1.7f * dpi) { StartCap = LineCap.Round, EndCap = LineCap.Round, LineJoin = LineJoin.Round })
            g.DrawLines(p, new[] { new PointF((sx - 4) * dpi, (sy - 5) * dpi), new PointF((sx + 1) * dpi, sy * dpi), new PointF((sx - 4) * dpi, (sy + 5) * dpi) });
    }

    void DesenharFechar(Graphics g, bool sobre)
    {
        if (sobre) using (var b = new SolidBrush(Color.FromArgb(56, 56, 61))) g.FillEllipse(b, Px(Fechar));
        float x = Fechar.X + Fechar.Width / 2, y = Fechar.Y + Fechar.Height / 2; const float L = 5;
        using (var p = new Pen(sobre ? Claro : Color.FromArgb(150, 150, 158), 1.8f * dpi) { StartCap = LineCap.Round, EndCap = LineCap.Round })
        {
            g.DrawLine(p, (x - L) * dpi, (y - L) * dpi, (x + L) * dpi, (y + L) * dpi);
            g.DrawLine(p, (x - L) * dpi, (y + L) * dpi, (x + L) * dpi, (y - L) * dpi);
        }
    }

    // ---- mouse e teclado

    protected override bool Clicavel(PointF m) { return Fechar.Contains(m) || CorEm(m) >= 0 || LinhaEm(m) >= 0; }

    void Usar(Linha l) { if (l.Chave != null) l.Chave.Trocar(); else l.Fazer(); }
    void Escolher(int cor) { mudarCor(cor); falaAte = tempo.Elapsed.TotalSeconds + 1.2; }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        if (e.Button != MouseButtons.Left) return;
        mouse = e.Location; foco = -1; PointF m = Mouse();
        if (Fechar.Contains(m)) Close();
        else if (CorEm(m) >= 0) Escolher(CorEm(m));
        else if (LinhaEm(m) >= 0) Usar(linhas[LinhaEm(m)]);
        else Pegar(e.Location);
    }

    protected override bool ProcessCmdKey(ref Message msg, Keys k)
    {
        int n = Cor.Todas.Length;
        if (k == Keys.Escape) Close();
        else if (k == Keys.Down || k == Keys.Tab) foco = (foco + 1) % linhas.Count;
        else if (k == Keys.Up || k == (Keys.Tab | Keys.Shift)) foco = foco <= 0 ? linhas.Count - 1 : foco - 1;
        else if (k == Keys.Right) Escolher((Cor.Atual + 1) % n);
        else if (k == Keys.Left) Escolher((Cor.Atual + n - 1) % n);
        else if ((k == Keys.Enter || k == Keys.Space) && foco >= 0) Usar(linhas[foco]);
        else return base.ProcessCmdKey(ref msg, k);
        return true;
    }

    protected override void Dispose(bool tudo)
    {
        if (tudo)
        {
            relogio.Dispose();
            foreach (IDisposable d in new IDisposable[] { folha, fNome, fLinha, fNota, fTopo }) if (d != null) d.Dispose();
            folha = null;
        }
        base.Dispose(tudo);
    }
}
