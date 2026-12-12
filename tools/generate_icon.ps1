Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$assets = Join-Path $root 'assets'
New-Item -ItemType Directory -Path $assets -Force | Out-Null

function New-RoundedPath([float]$x, [float]$y, [float]$w, [float]$h, [float]$r) {
    $path = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $d = $r * 2
    $path.AddArc($x, $y, $d, $d, 180, 90)
    $path.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $path.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90)
    $path.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $path.CloseFigure()
    return $path
}

function New-IconBitmap([int]$size) {
    $bmp = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)
    $scale = $size / 256.0

    $bgPath = New-RoundedPath (10 * $scale) (10 * $scale) (236 * $scale) (236 * $scale) (56 * $scale)
    $bgRect = [System.Drawing.RectangleF]::new(10 * $scale, 10 * $scale, 236 * $scale, 236 * $scale)
    $bgBrush = [System.Drawing.Drawing2D.LinearGradientBrush]::new(
        $bgRect,
        [System.Drawing.Color]::FromArgb(255, 48, 45, 54),
        [System.Drawing.Color]::FromArgb(255, 22, 21, 26),
        70
    )
    $g.FillPath($bgBrush, $bgPath)
    $borderPen = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(255, 89, 84, 97), [Math]::Max(1, 5 * $scale))
    $g.DrawPath($borderPen, $bgPath)

    $haloBrush = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(28, 255, 180, 171))
    $g.FillEllipse($haloBrush, 38 * $scale, 44 * $scale, 180 * $scale, 180 * $scale)

    $hookPen = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(255, 245, 241, 246), [Math]::Max(2, 18 * $scale))
    $hookPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $hookPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $hookPen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
    $hookPen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
    $g.DrawBezier(
        $hookPen,
        158 * $scale, 42 * $scale,
        154 * $scale, 92 * $scale,
        158 * $scale, 136 * $scale,
        148 * $scale, 170 * $scale
    )
    $g.DrawBezier(
        $hookPen,
        148 * $scale, 170 * $scale,
        139 * $scale, 211 * $scale,
        82 * $scale, 210 * $scale,
        82 * $scale, 170 * $scale
    )
    $g.DrawLine(
        $hookPen,
        82 * $scale, 170 * $scale,
        87 * $scale, 148 * $scale
    )

    $floatBrush = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(255, 255, 180, 171))
    $floatOutline = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(255, 105, 0, 5), [Math]::Max(1, 5 * $scale))
    $g.FillEllipse($floatBrush, 140 * $scale, 54 * $scale, 36 * $scale, 36 * $scale)
    $g.DrawEllipse($floatOutline, 140 * $scale, 54 * $scale, 36 * $scale, 36 * $scale)

    $waterPen = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(255, 108, 219, 156), [Math]::Max(1, 8 * $scale))
    $waterPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $waterPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawArc($waterPen, 40 * $scale, 214 * $scale, 176 * $scale, 26 * $scale, 8, 164)

    $bgPath.Dispose(); $bgBrush.Dispose(); $borderPen.Dispose(); $haloBrush.Dispose()
    $hookPen.Dispose(); $floatBrush.Dispose(); $floatOutline.Dispose(); $waterPen.Dispose(); $g.Dispose()
    return $bmp
}

$sizes = @(256, 128, 64, 48, 32, 24, 16)
$images = @()
foreach ($size in $sizes) {
    $bmp = New-IconBitmap $size
    $ms = [System.IO.MemoryStream]::new()
    if ($size -eq 256) {
        $bmp.Save((Join-Path $assets 'autofish-256.png'), [System.Drawing.Imaging.ImageFormat]::Png)
    }
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $images += ,@($size, $ms.ToArray())
    $ms.Dispose(); $bmp.Dispose()
}

$icoPath = Join-Path $assets 'autofish.ico'
$fs = [System.IO.File]::Create($icoPath)
$writer = [System.IO.BinaryWriter]::new($fs)
$writer.Write([uint16]0)
$writer.Write([uint16]1)
$writer.Write([uint16]$images.Count)
$offset = 6 + (16 * $images.Count)
foreach ($entry in $images) {
    $size = [int]$entry[0]
    $bytes = [byte[]]$entry[1]
    $writer.Write([byte]$(if ($size -ge 256) { 0 } else { $size }))
    $writer.Write([byte]$(if ($size -ge 256) { 0 } else { $size }))
    $writer.Write([byte]0)
    $writer.Write([byte]0)
    $writer.Write([uint16]1)
    $writer.Write([uint16]32)
    $writer.Write([uint32]$bytes.Length)
    $writer.Write([uint32]$offset)
    $offset += $bytes.Length
}
foreach ($entry in $images) {
    $writer.Write([byte[]]$entry[1])
}
$writer.Dispose(); $fs.Dispose()
Get-Item -LiteralPath $icoPath, (Join-Path $assets 'autofish-256.png') | Select-Object FullName, Length
