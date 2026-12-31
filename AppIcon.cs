using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;

namespace FolderDlnaServer;

internal static class AppIcon
{
    private static readonly Color Signal = Color.FromArgb(0xF0, 0x5A, 0x2F);
    private static readonly Color Ink = Color.FromArgb(0x17, 0x13, 0x0F);

    public static Icon CreateIcon(int size)
    {
        using var bitmap = new Bitmap(size, size);
        using (var graphics = Graphics.FromImage(bitmap))
        {
            graphics.SmoothingMode = SmoothingMode.AntiAlias;
            graphics.PixelOffsetMode = PixelOffsetMode.HighQuality;
            graphics.Clear(Color.Transparent);
            DrawTile(graphics, new Rectangle(0, 0, size, size));
        }

        var handle = bitmap.GetHicon();
        try
        {
            using var icon = Icon.FromHandle(handle);
            return (Icon)icon.Clone();
        }
        finally
        {
            _ = DestroyIcon(handle);
        }
    }

    /// <summary>Dibuja el símbolo Emisora sin caja, en el color indicado, para la barra de título.</summary>
    public static void DrawMark(Graphics graphics, Rectangle bounds, Color color)
    {
        var size = Math.Min(bounds.Width, bounds.Height);
        if (size <= 0)
        {
            return;
        }

        var scale = size / 64f;
        var left = bounds.X + (bounds.Width - size) / 2f;
        var top = bounds.Y + (bounds.Height - size) / 2f;
        var state = graphics.Save();
        graphics.SmoothingMode = SmoothingMode.AntiAlias;
        DrawGeometry(graphics, color, (x, y) => new PointF(left + x * scale, top + y * scale), scale);
        graphics.Restore(state);
    }

    /// <summary>Icono de app: caja naranja de señal con el símbolo en tinta.</summary>
    private static void DrawTile(Graphics graphics, Rectangle bounds)
    {
        var size = Math.Min(bounds.Width, bounds.Height);
        var scale = size / 64f;

        using var background = new SolidBrush(Signal);
        using var shape = RoundedRect(new RectangleF(bounds.X, bounds.Y, bounds.Width, bounds.Height), 15f * scale);
        graphics.FillPath(background, shape);

        var state = graphics.Save();
        graphics.SetClip(shape);
        PointF Map(float x, float y) => new(
            bounds.X + (6.92f + x * 0.78f) * scale,
            bounds.Y + (7.11f + y * 0.78f) * scale);
        DrawGeometry(graphics, Ink, Map, scale * 0.78f);
        graphics.Restore(state);
    }

    private static void DrawGeometry(Graphics graphics, Color color, Func<float, float, PointF> map, float scale)
    {
        using var arcPen = new Pen(color, 4.4f * scale)
        {
            StartCap = LineCap.Round,
            EndCap = LineCap.Round
        };
        var arcsCenter = map(39, 23);
        DrawArc(graphics, arcPen, arcsCenter, 12f * scale, -50f, 60f);
        DrawArc(graphics, arcPen, arcsCenter, 19f * scale, -50f, 60f);

        using var cablePen = new Pen(color, 7.2f * scale)
        {
            StartCap = LineCap.Round,
            EndCap = LineCap.Round,
            LineJoin = LineJoin.Round
        };
        using var cable = new GraphicsPath();
        var left = map(9, 22);
        var bottom = map(24, 54);
        var right = map(39, 23);
        cable.AddLine(left, bottom);
        cable.AddLine(bottom, right);
        graphics.DrawPath(cablePen, cable);

        using var dot = new SolidBrush(color);
        FillDot(graphics, dot, left, 4.6f * scale);
        FillDot(graphics, dot, right, 4.6f * scale);
    }

    private static void DrawArc(Graphics graphics, Pen pen, PointF center, float radius, float startAngle, float sweepAngle)
    {
        graphics.DrawArc(pen, center.X - radius, center.Y - radius, radius * 2, radius * 2, startAngle, sweepAngle);
    }

    private static void FillDot(Graphics graphics, Brush brush, PointF center, float radius)
    {
        graphics.FillEllipse(brush, center.X - radius, center.Y - radius, radius * 2, radius * 2);
    }

    private static GraphicsPath RoundedRect(RectangleF rectangle, float radius)
    {
        var path = new GraphicsPath();
        var diameter = radius * 2;
        var arc = new RectangleF(rectangle.Location, new SizeF(diameter, diameter));
        path.AddArc(arc, 180, 90);
        arc.X = rectangle.Right - diameter;
        path.AddArc(arc, 270, 90);
        arc.Y = rectangle.Bottom - diameter;
        path.AddArc(arc, 0, 90);
        arc.X = rectangle.Left;
        path.AddArc(arc, 90, 90);
        path.CloseFigure();
        return path;
    }

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool DestroyIcon(IntPtr handle);
}
