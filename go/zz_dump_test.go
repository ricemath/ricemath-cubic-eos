package cubiceos_test

import (
	"encoding/json"
	"os"
	"testing"
)

func TestZZDump(t *testing.T) {
	res := map[string]string{}
	for k, f := range readmeExamples() {
		res[k] = runReadmeExample(t, f)
	}
	data, err := json.Marshal(res)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile("zz_out.json", data, 0o600); err != nil {
		t.Fatal(err)
	}
}
