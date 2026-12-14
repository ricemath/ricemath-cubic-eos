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
	data, _ := json.Marshal(res)
	_ = os.WriteFile("zz_out.json", data, 0o600)
}
