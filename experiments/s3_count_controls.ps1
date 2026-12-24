# Experiment S3, layer A: what does an app tell Windows about its controls?
#
# Uses UI Automation, which is built into Windows. Nothing to install.
# PRIVACY: takes no screenshots and presses nothing. It checks WHETHER a control
# has a name, but never prints or saves the name itself. Only counts are output.
#
# Example:  .\s3_count_controls.ps1 -ProcessName explorer -WindowClass CabinetWClass

param(
    [Parameter(Mandatory)] [string] $ProcessName,
    [string] $WindowClass = "",     # narrows the choice when a process has many windows
    [int] $MaxControls = 5000,      # safety limits, so a huge app can't hang the test
    [int] $MaxSeconds = 40
)

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$AE = [System.Windows.Automation.AutomationElement]
$processIds = @(Get-Process -Name $ProcessName -ErrorAction SilentlyContinue | ForEach-Object Id)

# Find the app's top-level windows and keep the largest one.
$best = $null; $bestArea = 0
$all = $AE::RootElement.FindAll("Children", [System.Windows.Automation.Condition]::TrueCondition)
foreach ($w in $all) {
    try {
        $c = $w.Current
        if ($processIds -notcontains $c.ProcessId) { continue }
        if ($WindowClass -and $c.ClassName -ne $WindowClass) { continue }
        $r = $c.BoundingRectangle
        if ($r.IsEmpty) { continue }
        if ($r.Width * $r.Height -gt $bestArea) { $best = $w; $bestArea = $r.Width * $r.Height }
    } catch { }   # a window can close while we look at it
}
if ($null -eq $best) { Write-Output "$ProcessName : no visible window found"; exit 1 }

# Things a person can click, type in or choose.
$clickable = "Button","CheckBox","ComboBox","Edit","Hyperlink","ListItem","MenuItem",
             "RadioButton","Slider","Spinner","SplitButton","TabItem","TreeItem","DataItem"

# Walk through every control, one level at a time.
$walker = [System.Windows.Automation.TreeWalker]::ControlViewWalker
$queue = New-Object System.Collections.Queue
$queue.Enqueue($best)
$total = 0; $visible = 0; $usable = 0; $named = 0; $errors = 0; $types = @{}
$timer = [Diagnostics.Stopwatch]::StartNew()
while ($queue.Count -gt 0 -and $total -lt $MaxControls -and $timer.Elapsed.TotalSeconds -lt $MaxSeconds) {
    $e = $queue.Dequeue()
    try {
        $c = $e.Current
        $total++
        $type = $c.ControlType.ProgrammaticName -replace "ControlType\.", ""
        $types[$type] = 1 + $types[$type]
        if (-not $c.IsOffscreen -and -not $c.BoundingRectangle.IsEmpty) {
            $visible++
            if ($clickable -contains $type) {
                $usable++
                if ($c.Name) { $named++ }
            }
        }
        $child = $walker.GetFirstChild($e)
        while ($null -ne $child) { $queue.Enqueue($child); $child = $walker.GetNextSibling($child) }
    } catch { $errors++ }
}

[pscustomobject]@{
    App                = $ProcessName
    ControlsReported   = $total
    VisibleOnScreen    = $visible
    ClickableVisible   = $usable
    ClickableWithName  = $named
    Errors             = $errors
    Seconds            = [math]::Round($timer.Elapsed.TotalSeconds, 1)
    StoppedEarly       = ($queue.Count -gt 0)
    TopTypes           = (($types.GetEnumerator() | Sort-Object Value -Descending |
                           Select-Object -First 6 | ForEach-Object { "$($_.Key) $($_.Value)" }) -join ", ")
}
