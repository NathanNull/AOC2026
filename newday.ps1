param($daynum)
$daynum = $PSBoundParameters["daynum"]
$session = "session=53616c7465645f5f65081d6e4c0f88926033a3eee5720b7099024956f32a09851a097bb5ef3830e934b3c3f5b40e4fd318183876ef0f48737f67f4e1efe7de0c"

$null=New-Item -Force src/day$daynum.rs -Value (Get-Content -Raw src/template.rs)
$null=New-Item -Force src/tests/day$daynum-test.txt -Value $null
echo "Add line to main.rs: mod day$daynum;"
echo "Add line to main.rs: ... day$daynum::main, ..."