param([switch]$Tray,[switch]$Check,[switch]$Stop)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
[Windows.Forms.Application]::EnableVisualStyles()
$homeDir=$PSScriptRoot
$engine=Join-Path $homeDir 'aruaru-search.exe'
$llmRoot=Join-Path $env:LOCALAPPDATA 'Programs\aruaru-local-ai'
$llm=Join-Path $llmRoot 'aruaru-llm-local.exe'
$utf8=[Text.UTF8Encoding]::new($false)
$script:worker=$null
$script:aiProc=$null
$script:pending=$null
$script:exitRequested=$false
$script:root=''
$hash=[BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($utf8.GetBytes($homeDir.ToLowerInvariant())))
$quit=[Threading.EventWaitHandle]::new($false,[Threading.EventResetMode]::ManualReset,"Local\AruaruLocalStop-$hash")
if($Stop){[void]$quit.Set();Start-Sleep -Milliseconds 1500;exit}
$signal=[Threading.EventWaitHandle]::new($false,[Threading.EventResetMode]::AutoReset,'Local\AruaruLocalSearchShow')
$single=[Threading.Mutex]::new($false,'Local\AruaruLocalSearchDesktop')
if(!$Check -and !$single.WaitOne(0)){if(!$Tray){[void]$signal.Set()};exit}
$quit.Reset()
$script:owned=$false
function Start-LocalEngines {
    if(!$script:worker -or $script:worker.HasExited){
        $p=[Diagnostics.ProcessStartInfo]::new($engine,'local-worker')
        $p.UseShellExecute=$false
        $p.CreateNoWindow=$true
        $p.RedirectStandardInput=$true
        $p.RedirectStandardOutput=$true
        $p.StandardOutputEncoding=$utf8
        $p.WorkingDirectory=$homeDir
        $script:worker=[Diagnostics.Process]::Start($p)
    }
    if((!$script:aiProc -or $script:aiProc.HasExited) -and (Test-Path -LiteralPath $llm)){
        $existing=Get-Process -Name aruaru-llm-local -ErrorAction SilentlyContinue | Where-Object {$_.Path -eq $llm} | Select-Object -First 1
        if($existing){$script:aiProc=$existing;$script:owned=$false;return}
        if([Net.NetworkInformation.IPGlobalProperties]::GetIPGlobalProperties().GetActiveTcpListeners().Port -contains 4600){return}
        $p=[Diagnostics.ProcessStartInfo]::new($llm)
        $p.WorkingDirectory=$llmRoot
        $p.UseShellExecute=$false
        $p.CreateNoWindow=$true
        $p.EnvironmentVariables['ARUARU_LLM_EMBED_MODEL_DIR']=[IO.File]::ReadAllText((Join-Path $llmRoot 'model-path.txt')).Trim()
        $script:aiProc=[Diagnostics.Process]::Start($p);$script:owned=$true
    }
}
$form=[Windows.Forms.Form]::new()
$form.Text='aruaru-search  |  PC内検索'
$form.Font=[Drawing.Font]::new('Yu Gothic UI',10)
$form.ClientSize=[Drawing.Size]::new(850,535)
$form.MinimumSize=[Drawing.Size]::new(740,480)
$form.StartPosition='CenterScreen'
function New-Field($type,$text,$x,$y,$w,$h){
    $c=New-Object ('System.Windows.Forms.'+$type)
    $c.Text=$text
    $c.SetBounds($x,$y,$w,$h)
    $form.Controls.Add($c)
    return $c
}
$title=New-Field Label 'このPCのフォルダーを検索' 18 12 490 32
$title.Font=[Drawing.Font]::new('Yu Gothic UI',14,[Drawing.FontStyle]::Bold)
$folder=New-Field TextBox '' 20 54 675 30
$folder.ReadOnly=$true
$pick=New-Field Button 'フォルダー選択' 705 50 125 34
$query=New-Field TextBox '' 20 96 675 30
$go=New-Field Button '検索' 705 92 125 34
$form.AcceptButton=$go
$ai=New-Field CheckBox 'aruaru-llm で上位15件を並べ替える（PC内のみ）' 20 130 540 30
$ai.Checked=$true
$status=New-Field Label 'ファイル名と2 MiB以下のUTF-8テキストを検索します。空白区切りでAND検索。' 20 165 810 30
$list=New-Field ListView '' 20 195 810 280
$list.View='Details'
$list.FullRowSelect=$true
$list.MultiSelect=$false
$list.Anchor='Top,Bottom,Left,Right'
[void]$list.Columns.Add('ファイル',310)
[void]$list.Columns.Add('一致した行',465)
$open=New-Field Button '保存場所を開く' 20 487 150 34
$open.Anchor='Bottom,Left'
$note=New-Field Label '× で通知領域に戻ります。終了するには通知アイコンを右クリック。' 185 493 650 30
$note.Anchor='Bottom,Left'
$pick.Add_Click({
    $d=[Windows.Forms.FolderBrowserDialog]::new()
    $d.Description='検索するローカルフォルダーを選択'
    $d.ShowNewFolderButton=$false
    if($d.ShowDialog() -eq 'OK'){
        if([IO.DriveInfo]::new([IO.Path]::GetPathRoot($d.SelectedPath)).DriveType -notin 'Fixed','Removable'){$status.Text='ローカルドライブを選んでください。'}
        else{$folder.Text=$d.SelectedPath;$query.Focus()}
    }
    $d.Dispose()
})
$open.Add_Click({
    if($list.SelectedItems.Count){
        $path=$list.SelectedItems[0].Tag
        if(Test-Path -LiteralPath $path -PathType Leaf){Start-Process explorer.exe -ArgumentList ('/select,"'+$path+'"')}
    }
})
$go.Add_Click({
    if($script:pending){
        if(!$script:worker.HasExited){$script:worker.Kill()}
        $script:pending=$null;$go.Text='検索';$status.Text='中止しました。';return
    }
    if(!$folder.Text -or !$query.Text.Trim()){$status.Text='フォルダーと検索語を指定してください。';return}
    try{
        Start-LocalEngines
        $useAi=$ai.Checked -and $script:aiProc -and !$script:aiProc.HasExited
        if($useAi){$useAi=[bool](Get-NetTCPConnection -LocalAddress 127.0.0.1 -LocalPort 4600 -State Listen -OwningProcess $script:aiProc.Id -ErrorAction SilentlyContinue)}
        $script:root=$folder.Text
        $request=([int]$useAi).ToString()+"`t"+$script:root+"`t"+$query.Text+"`n"
        $bytes=$utf8.GetBytes($request)
        $list.Items.Clear()
        $script:worker.StandardInput.BaseStream.Write($bytes,0,$bytes.Length)
        $script:worker.StandardInput.BaseStream.Flush()
        $script:pending=$script:worker.StandardOutput.ReadLineAsync()
        $go.Text='中止';$status.Text='PC内を検索中…'
    }catch{$status.Text=$_.Exception.Message}
})
$icon=[Windows.Forms.NotifyIcon]::new()
$icon.Icon=[Drawing.SystemIcons]::Application
$icon.Text='aruaru-search | PC内検索'
$icon.ContextMenuStrip=[Windows.Forms.ContextMenuStrip]::new()
function Show-SearchWindow {$form.Show();$form.WindowState='Normal';$form.Activate()}
[void]$icon.ContextMenuStrip.Items.Add('検索を開く',$null,{Show-SearchWindow})
[void]$icon.ContextMenuStrip.Items.Add('終了',$null,{$script:exitRequested=$true;[Windows.Forms.Application]::Exit()})
$icon.Add_DoubleClick({Show-SearchWindow})
$form.Add_FormClosing({param($sender,$e) if(!$script:exitRequested -and $e.CloseReason -eq 'UserClosing'){$e.Cancel=$true;$form.Hide()}})
$timer=[Windows.Forms.Timer]::new()
$timer.Interval=500
$script:counter=0
$timer.Add_Tick({
    try{
        if($quit.WaitOne(0)){$script:exitRequested=$true;[Windows.Forms.Application]::Exit();return}
        if($signal.WaitOne(0)){Show-SearchWindow}
        $script:counter++
        if($script:counter%60 -eq 0){Start-LocalEngines}
        if($script:pending -and $script:pending.IsCompleted){
            $task=$script:pending;$script:pending=$null;$go.Text='検索'
            $raw=$task.GetAwaiter().GetResult()
            if(!$raw){throw '検索プロセスが終了しました。'}
            $r=ConvertFrom-Json -InputObject $raw
            if($r.error){throw $r.error}
            foreach($row in $r.results){
                $item=$list.Items.Add($row.link)
                [void]$item.SubItems.Add($row.snippet)
                $item.Tag=Join-Path $script:root $row.link
            }
            $status.Text="一致 $($r.matches) 件（上位100件） / $($r.scanned) ファイル  ·  $($r.cpu)  ·  AI $($r.ai)"
        }
    }catch{$status.Text=$_.Exception.Message}
})
if($Check){$form.Dispose();$icon.Dispose();'UI ready';return}
try{
    Start-LocalEngines
    $icon.Visible=$true
    $timer.Start()
    if(!$Tray){Show-SearchWindow}
    [Windows.Forms.Application]::Run()
}finally{
    $timer.Stop();$icon.Visible=$false;$icon.Dispose()
    if($script:worker -and !$script:worker.HasExited){$script:worker.StandardInput.Close()}
    if($script:owned -and $script:aiProc -and !$script:aiProc.HasExited){$script:aiProc.Kill()}
    $single.ReleaseMutex()
}

